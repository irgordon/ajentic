use super::*;
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};

struct Fixture(std::path::PathBuf);
impl Fixture {
    fn new() -> Self {
        let mut random = [0u8; 16];
        OsEntropy.fill(&mut random).unwrap();
        let name = crate::integrity::Digest::of_bytes(&random);
        let dir = std::env::temp_dir().join(&name.as_str()[7..]);
        std::fs::DirBuilder::new().mode(0o700).create(&dir).unwrap();
        Self(dir)
    }
    fn file(&self, name: &str, bytes: &[u8]) {
        use std::io::Write;
        let mut file = std::fs::OpenOptions::new()
            .create_new(true)
            .write(true)
            .mode(0o600)
            .open(self.0.join(name))
            .unwrap();
        file.write_all(bytes).unwrap();
    }
    fn fd(&self) -> OwnedFd {
        fs::open(
            &self.0,
            OFlags::RDONLY | OFlags::DIRECTORY | OFlags::CLOEXEC,
            Mode::empty(),
        )
        .unwrap()
    }
}
impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

#[test]
fn secure_enrollment_rejects_symlink_and_oversize() {
    let fixture = Fixture::new();
    fixture.file("principals", b"1001 user operator\n");
    std::os::unix::fs::symlink("principals", fixture.0.join("alias")).unwrap();
    let fd = fixture.fd();
    let owner = geteuid().as_raw();
    assert!(read_enrollment_at(&fd, "principals", owner).is_ok());
    assert!(read_enrollment_at(&fd, "alias", owner).is_err());
    assert!(read_enrollment_at(&fd, "../outside", owner).is_err());
    fixture.file("oversize", &vec![b'x'; CONFIG_MAX + 1]);
    assert_eq!(
        read_enrollment_at(&fd, "oversize", owner),
        Err(IdentityError::InvalidEnrollment)
    );
    assert!(read_enrollment_at(&fd, ".", owner).is_err());
}

#[test]
fn parser_rejects_ambiguous_and_privileged_mappings() {
    assert!(parse_enrollments("1001 alice operator\n1002 bob observer", 1003).is_ok());
    for bad in [
        "1001 alice operator\n1001 bob observer",
        "1001 alice operator\n1002 alice observer",
        "0 root operator",
        "1003 self observer",
        "1001 alice operator extra",
        "1001 alice admin",
        "1001 alice operator,observer",
    ] {
        assert!(parse_enrollments(bad, 1003).is_err(), "{bad}");
    }
}

#[test]
fn kernel_credentials_and_exact_request_are_required() {
    let (a, b) = net::socketpair(
        AddressFamily::UNIX,
        SocketType::SEQPACKET,
        SocketFlags::CLOEXEC,
        None,
    )
    .unwrap();
    sockopt::set_socket_passcred(&b, true).unwrap();
    let expected = sockopt::socket_peercred(&b).unwrap();
    net::send(&a, b"authenticate-v1:operator", SendFlags::NOSIGNAL).unwrap();
    assert!(matches!(
        receive_authenticated_request(&b, expected),
        Err(IdentityError::InvalidIngressRequest)
    ));
    let expected = sockopt::socket_peercred(&b).unwrap();
    net::send(&a, REQUEST, SendFlags::NOSIGNAL).unwrap();
    let actual = receive_authenticated_request(&b, expected);
    if geteuid().as_raw() == 0 {
        assert!(actual.is_err());
    } else {
        assert_eq!(actual.unwrap().uid(), geteuid().as_raw());
    }
}

#[test]
fn kernel_confinement_rejects_ancestor_symlink_fifo_and_wrong_owner() {
    let fixture = Fixture::new();
    let fd = fixture.fd();
    let owner = geteuid().as_raw();
    fs::mkdirat(&fd, "parent", Mode::RUSR | Mode::WUSR | Mode::XUSR).unwrap();
    fixture.file("parent/principals", b"1001 alice operator\n");
    std::os::unix::fs::symlink("parent", fixture.0.join("alias-parent")).unwrap();
    assert!(read_enrollment_at(&fd, "parent/principals", owner).is_ok());
    assert!(read_enrollment_at(&fd, "alias-parent/principals", owner).is_err());
    assert!(read_enrollment_at(&fd, "parent/principals", owner.wrapping_add(1)).is_err());
    fs::mkfifoat(&fd, "fifo", Mode::RUSR | Mode::WUSR).unwrap();
    assert!(read_enrollment_at(&fd, "fifo", owner).is_err());
}

#[test]
fn authenticated_kernel_peer_maps_to_enrollment_and_returns_no_token() {
    let uid = geteuid().as_raw();
    if uid == 0 {
        return;
    }
    let (a, b) = net::socketpair(
        AddressFamily::UNIX,
        SocketType::SEQPACKET,
        SocketFlags::CLOEXEC,
        None,
    )
    .unwrap();
    sockopt::set_socket_passcred(&b, true).unwrap();
    let mut entropy = OsEntropy;
    let mut id = [0; AUTHORITY_ID_BYTES];
    entropy.fill(&mut id).unwrap();
    let enrollments = parse_enrollments(
        &format!("{uid} authenticated observer"),
        uid.wrapping_add(1),
    )
    .unwrap();
    let mut system = AuthoritySystem::internal_new(
        Box::new(entropy),
        Box::new(OsClock(Instant::now())),
        Policy::default(),
        id,
        enrollments,
    );
    net::send(&a, REQUEST, SendFlags::NOSIGNAL).unwrap();
    assert_eq!(
        response_for(&mut system, &b).unwrap(),
        "identity.authenticated:observer"
    );
    assert!(system.sessions.is_empty());
    assert!(system.principal_auths.is_empty());
    assert!(system.receipts.is_empty());
    // Correct kernel identity, but no enrollment in this authority.
    system.principals.clear();
    net::send(&a, REQUEST, SendFlags::NOSIGNAL).unwrap();
    assert_eq!(
        response_for(&mut system, &b),
        Err(IdentityError::UnknownCredential)
    );
}

#[test]
fn unexpected_descriptor_is_rejected() {
    use rustix::net::{SendAncillaryBuffer, SendAncillaryMessage};
    use std::io::IoSlice;
    let (a, b) = net::socketpair(
        AddressFamily::UNIX,
        SocketType::SEQPACKET,
        SocketFlags::CLOEXEC,
        None,
    )
    .unwrap();
    sockopt::set_socket_passcred(&b, true).unwrap();
    let mut storage = [MaybeUninit::uninit(); rustix::cmsg_space!(ScmRights(1))];
    let mut cmsg = SendAncillaryBuffer::new(&mut storage);
    let descriptors = [a.as_fd()];
    assert!(cmsg.push(SendAncillaryMessage::ScmRights(&descriptors)));
    net::sendmsg(&a, &[IoSlice::new(REQUEST)], &mut cmsg, SendFlags::NOSIGNAL).unwrap();
    assert!(matches!(
        receive_authenticated_request(&b, sockopt::socket_peercred(&b).unwrap()),
        Err(IdentityError::InvalidIngressRequest)
    ));
}
