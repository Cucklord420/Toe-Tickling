// SPDX-License-Identifier: AGPL-3.0-only
//! Darwin checks for the private transaction engine. An ACL is never copied
//! into the journal, so even a deny-only ACL must prevent replacement.

use crate::Result;
use std::os::fd::{AsFd, AsRawFd, BorrowedFd};

// The journal records mode only. Darwin open(2) gives a replacement file the
// effective UID and its containing directory's GID. Reject any other identity.
pub(super) fn check_file_owner(uid: u32, gid: u32, parent_gid: u32) -> Result<()> {
    if uid != rustix::process::geteuid().as_raw() || gid != parent_gid {
        return Err("Cannot reproduce macOS file owner or group during replacement".into());
    }
    Ok(())
}

pub(super) fn check_handle(handle: &impl AsFd) -> Result<()> {
    let fd = handle.as_fd();
    let mount = rustix::fs::fstatfs(fd)
        .map_err(|error| format!("Cannot inspect macOS mutation volume: {error}"))?;
    check_mount(&mount)?;
    check_capabilities(query(
        fd,
        libc::ATTR_CMN_RETURNED_ATTRS,
        libc::ATTR_VOL_INFO | libc::ATTR_VOL_CAPABILITIES,
    )?)?;
    check_acl(fd)
}

fn check_mount(mount: &rustix::fs::StatFs) -> Result<()> {
    let name = mount.f_fstypename.map(|byte| byte as u8);
    let unsafe_flags = libc::MNT_IGNORE_OWNERSHIP | libc::MNT_UNION | libc::MNT_EXPORTED;
    if !name.starts_with(b"apfs\0")
        || mount.f_owner != 0
        || mount.f_flags & libc::MNT_LOCAL as u32 == 0
        || mount.f_flags & unsafe_flags as u32 != 0
    {
        return Err("Expected a local, system-mounted APFS volume with ownership enabled".into());
    }
    Ok(())
}

// Darwin getattrlist(2) packs a byte count, attribute_set_t and
// vol_capabilities_attr_t in native 32-bit words. Require both the capability
// and its validity bit before interpreting an empty object ACL.
fn check_capabilities(reply: [u32; 14]) -> Result<()> {
    let required = libc::VOL_CAP_INT_EXTENDED_SECURITY | libc::VOL_CAP_INT_RENAME_EXCL;
    let [
        bytes,
        common,
        volume,
        directory,
        file,
        fork,
        format,
        interfaces,
        _,
        _,
        valid_format,
        valid_interfaces,
        _,
        _,
    ] = reply;
    if bytes as usize != size_of_val(&reply)
        || common != libc::ATTR_CMN_RETURNED_ATTRS
        || volume != libc::ATTR_VOL_CAPABILITIES
        || directory | file | fork != 0
        || valid_format & libc::VOL_CAP_FMT_NO_PERMISSIONS == 0
        || format & libc::VOL_CAP_FMT_NO_PERMISSIONS != 0
        || interfaces & valid_interfaces & required != required
    {
        return Err("Cannot establish macOS permission, ACL and exclusive rename support".into());
    }
    Ok(())
}

fn check_acl(fd: BorrowedFd<'_>) -> Result<()> {
    // With only ATTR_CMN_EXTENDED_SECURITY requested, the sole accepted
    // response is a complete, empty attrreference_t immediately after the
    // length word. Never follow its offset or parse an opaque ACL payload.
    let reply: [u32; 3] = query(fd, libc::ATTR_CMN_EXTENDED_SECURITY, 0)?;
    let reference_size = size_of::<libc::attrreference_t>() as u32;
    if reply != [size_of_val(&reply) as u32, reference_size, 0] {
        return Err("Refusing a macOS extended ACL or an ambiguous security response".into());
    }
    Ok(())
}

fn query<const N: usize>(fd: BorrowedFd<'_>, common: u32, volume: u32) -> Result<[u32; N]> {
    let mut request = libc::attrlist {
        bitmapcount: libc::ATTR_BIT_MAP_COUNT,
        reserved: 0,
        commonattr: common,
        volattr: volume,
        dirattr: 0,
        fileattr: 0,
        forkattr: 0,
    };
    let mut reply = [0_u32; N];
    // SAFETY: the descriptor is borrowed for the call. The request uses the
    // SDK layout and the separate, aligned output buffer is writable for
    // exactly the supplied byte count. Darwin retains neither pointer.
    // REPORT_FULLSIZE makes truncation visible to both fixed-layout checks.
    let result = unsafe {
        libc::fgetattrlist(
            fd.as_raw_fd(),
            (&raw mut request).cast(),
            reply.as_mut_ptr().cast(),
            size_of_val(&reply),
            libc::FSOPT_REPORT_FULLSIZE,
        )
    };
    if result != 0 {
        return Err(format!(
            "Cannot query macOS security attributes: {}",
            std::io::Error::last_os_error()
        ));
    }
    Ok(reply)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::net::UnixStream;

    #[test]
    fn replacement_must_reproduce_the_original_owner_and_group() {
        let user = rustix::process::geteuid().as_raw();
        let group = rustix::process::getegid().as_raw();
        check_file_owner(user, group, group).unwrap();
        assert!(check_file_owner(0, group, group).is_err());
        assert!(check_file_owner(user, group.wrapping_add(1), group).is_err());
    }

    #[test]
    fn acl_query_errors_do_not_mean_no_acl() {
        let (socket, _peer) = UnixStream::pair().unwrap();
        assert!(check_acl(socket.as_fd()).is_err());
    }

    #[test]
    fn reject_foreign_remote_unowned_or_unsupported_mounts() {
        let file = tempfile::tempfile().unwrap();
        let original = rustix::fs::fstatfs(&file).unwrap();
        check_mount(&original).unwrap();
        for flag in [
            libc::MNT_IGNORE_OWNERSHIP,
            libc::MNT_UNION,
            libc::MNT_EXPORTED,
        ] {
            let mut changed = original;
            changed.f_flags |= flag as u32;
            assert!(check_mount(&changed).is_err());
        }
        let mut changed = original;
        changed.f_flags &= !(libc::MNT_LOCAL as u32);
        assert!(check_mount(&changed).is_err());
        let mut changed = original;
        changed.f_owner = u32::MAX;
        assert!(check_mount(&changed).is_err());
        let mut changed = original;
        changed.f_fstypename.fill(0);
        assert!(check_mount(&changed).is_err());
    }

    #[test]
    fn unknown_or_missing_capabilities_and_truncated_replies_fail_closed() {
        let file = tempfile::tempfile().unwrap();
        let reply = query(
            file.as_fd(),
            libc::ATTR_CMN_RETURNED_ATTRS,
            libc::ATTR_VOL_INFO | libc::ATTR_VOL_CAPABILITIES,
        )
        .unwrap();
        check_capabilities(reply).unwrap();
        for index in [0, 1, 2, 10] {
            let mut changed = reply;
            changed[index] = 0;
            assert!(check_capabilities(changed).is_err());
        }
        for bit in [
            libc::VOL_CAP_INT_EXTENDED_SECURITY,
            libc::VOL_CAP_INT_RENAME_EXCL,
        ] {
            for index in [7, 11] {
                let mut changed = reply;
                changed[index] &= !bit;
                assert!(check_capabilities(changed).is_err());
            }
        }
        let mut changed = reply;
        changed[6] |= libc::VOL_CAP_FMT_NO_PERMISSIONS;
        assert!(check_capabilities(changed).is_err());
    }
}
