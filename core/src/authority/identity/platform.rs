//! Linux x86-64 OS boundary for authenticated identity. No public OS proof constructor.
use super::{
    parse_enrollments, AuthoritySystem, Clock, EntropySource, IdentityError, Policy, Role,
    AUTHORITY_ID_BYTES,
};
use rustix::fd::{AsFd, OwnedFd};
use rustix::fs::{self, FileType, Mode, OFlags, ResolveFlags};
use rustix::io::{self, Errno};
use rustix::net::{
    self, sockopt, AddressFamily, RecvAncillaryBuffer, RecvAncillaryMessage, RecvFlags,
    ReturnFlags, SendFlags, SocketAddrUnix, SocketFlags, SocketType,
};
use rustix::process::geteuid;
use rustix::rand::{getrandom, GetRandomFlags};
use std::io::IoSliceMut;
use std::mem::MaybeUninit;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

const CONFIG_MAX: usize = 64 * 1024;
const SOCKET_PATH: &str = "/run/ajentic/authority.sock";
const REQUEST: &[u8] = b"authenticate-v1";

pub(super) struct AuthenticatedPeer {
    uid: u32,
}

impl AuthenticatedPeer {
    pub(super) fn uid(&self) -> u32 {
        self.uid
    }
}

struct OsEntropy;
impl EntropySource for OsEntropy {
    fn fill(&mut self, mut bytes: &mut [u8]) -> Result<(), IdentityError> {
        while !bytes.is_empty() {
            match getrandom(&mut *bytes, GetRandomFlags::empty()) {
                Ok(0) => return Err(IdentityError::EntropyUnavailable),
                Ok(n) => bytes = &mut bytes[n..],
                Err(Errno::INTR) => continue,
                Err(_) => return Err(IdentityError::EntropyUnavailable),
            }
        }
        Ok(())
    }
}

struct OsClock(Instant);
impl Clock for OsClock {
    fn wall_seconds(&self) -> u64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|value| value.as_secs())
            .unwrap_or(0)
    }
    fn monotonic_seconds(&self) -> u64 {
        self.0.elapsed().as_secs()
    }
}

fn rejected_source(_: Errno) -> IdentityError {
    IdentityError::UntrustedEnrollmentSource
}
fn ingress_failure(_: Errno) -> IdentityError {
    IdentityError::IngressUnavailable
}

fn check_directory(fd: impl AsFd, owner: u32) -> Result<(), IdentityError> {
    let stat = fs::fstat(fd).map_err(rejected_source)?;
    if stat.st_uid != owner
        || stat.st_mode & 0o022 != 0
        || FileType::from_raw_mode(stat.st_mode) != FileType::Directory
    {
        return Err(IdentityError::UntrustedEnrollmentSource);
    }
    Ok(())
}

fn child_directory(parent: impl AsFd, name: &str, owner: u32) -> Result<OwnedFd, IdentityError> {
    let fd = fs::openat2(
        parent,
        name,
        OFlags::RDONLY | OFlags::DIRECTORY | OFlags::CLOEXEC | OFlags::NOFOLLOW,
        Mode::empty(),
        ResolveFlags::BENEATH | ResolveFlags::NO_SYMLINKS | ResolveFlags::NO_MAGICLINKS,
    )
    .map_err(rejected_source)?;
    check_directory(&fd, owner)?;
    Ok(fd)
}

fn root_directory() -> Result<OwnedFd, IdentityError> {
    let fd = fs::open(
        "/",
        OFlags::RDONLY | OFlags::DIRECTORY | OFlags::CLOEXEC | OFlags::NOFOLLOW,
        Mode::empty(),
    )
    .map_err(rejected_source)?;
    check_directory(&fd, 0)?;
    Ok(fd)
}

fn read_enrollment_at(dir: impl AsFd, filename: &str, owner: u32) -> Result<String, IdentityError> {
    let fd = fs::openat2(
        dir,
        filename,
        OFlags::RDONLY | OFlags::CLOEXEC | OFlags::NOFOLLOW | OFlags::NONBLOCK,
        Mode::empty(),
        ResolveFlags::BENEATH | ResolveFlags::NO_SYMLINKS | ResolveFlags::NO_MAGICLINKS,
    )
    .map_err(rejected_source)?;
    let stat = fs::fstat(&fd).map_err(rejected_source)?;
    if stat.st_uid != owner
        || stat.st_mode & 0o022 != 0
        || FileType::from_raw_mode(stat.st_mode) != FileType::RegularFile
    {
        return Err(IdentityError::UntrustedEnrollmentSource);
    }
    let mut bytes = Vec::with_capacity(CONFIG_MAX + 1);
    let mut chunk = [0u8; 4096];
    loop {
        let remaining = CONFIG_MAX + 1 - bytes.len();
        if remaining == 0 {
            return Err(IdentityError::InvalidEnrollment);
        }
        let limit = remaining.min(chunk.len());
        match io::read(&fd, &mut chunk[..limit]) {
            Ok(0) => break,
            Ok(n) => bytes.extend_from_slice(&chunk[..n]),
            Err(Errno::INTR) => continue,
            Err(_) => return Err(IdentityError::UntrustedEnrollmentSource),
        }
    }
    String::from_utf8(bytes).map_err(|_| IdentityError::InvalidEnrollment)
}

fn receive_authenticated_request(
    socket: &OwnedFd,
    expected: net::UCred,
) -> Result<AuthenticatedPeer, IdentityError> {
    let mut data = [0u8; 64];
    let mut ancillary_space =
        [MaybeUninit::uninit(); rustix::cmsg_space!(ScmCredentials(1), ScmRights(4))];
    let mut ancillary = RecvAncillaryBuffer::new(&mut ancillary_space);
    let message = net::recvmsg(
        socket,
        &mut [IoSliceMut::new(&mut data)],
        &mut ancillary,
        RecvFlags::CMSG_CLOEXEC,
    )
    .map_err(ingress_failure)?;
    let mut credential = None;
    let mut unexpected = false;
    for record in ancillary.drain() {
        match record {
            RecvAncillaryMessage::ScmCredentials(value) if credential.is_none() => {
                credential = Some(value)
            }
            RecvAncillaryMessage::ScmRights(descriptors) => {
                for fd in descriptors {
                    drop(fd);
                }
                unexpected = true;
            }
            _ => unexpected = true,
        }
    }
    if unexpected
        || message
            .flags
            .intersects(ReturnFlags::TRUNC | ReturnFlags::CTRUNC)
        || message.bytes != REQUEST.len()
        || data.get(..message.bytes) != Some(REQUEST)
    {
        return Err(IdentityError::InvalidIngressRequest);
    }
    let actual = credential.ok_or(IdentityError::UnknownCredential)?;
    if actual.uid != expected.uid
        || actual.gid != expected.gid
        || actual.pid != expected.pid
        || actual.uid.as_raw() == 0
    {
        return Err(IdentityError::UnknownCredential);
    }
    Ok(AuthenticatedPeer {
        uid: actual.uid.as_raw(),
    })
}

fn response_for(
    system: &mut AuthoritySystem,
    socket: &OwnedFd,
) -> Result<&'static str, IdentityError> {
    let expected = sockopt::socket_peercred(socket).map_err(ingress_failure)?;
    let peer = receive_authenticated_request(socket, expected)?;
    let role = system.authenticate_request(&peer)?;
    Ok(match role {
        Role::Operator => "identity.authenticated:operator",
        Role::Observer => "identity.authenticated:observer",
        Role::IdentityAdmin => "identity.authenticated:identity_admin",
    })
}

fn bind_listener() -> Result<OwnedFd, IdentityError> {
    let listener = net::socket_with(
        AddressFamily::UNIX,
        SocketType::SEQPACKET,
        SocketFlags::CLOEXEC,
        None,
    )
    .map_err(ingress_failure)?;
    sockopt::set_socket_passcred(&listener, true).map_err(ingress_failure)?;
    let address = SocketAddrUnix::new(SOCKET_PATH).map_err(ingress_failure)?;
    // The protected directory is owned by the isolated service UID. Restrict
    // before listen; never remove a pre-existing pathname.
    net::bind(&listener, &address).map_err(ingress_failure)?;
    fs::chmod(
        SOCKET_PATH,
        Mode::RUSR | Mode::WUSR | Mode::RGRP | Mode::WGRP,
    )
    .map_err(ingress_failure)?;
    net::listen(&listener, 16).map_err(ingress_failure)?;
    Ok(listener)
}

pub(super) fn serve() -> Result<(), IdentityError> {
    let service_uid = geteuid().as_raw();
    if service_uid == 0 {
        return Err(IdentityError::IngressUnavailable);
    }
    let root = root_directory()?;
    let etc = child_directory(&root, "etc", 0)?;
    let config = child_directory(&etc, "ajentic", 0)?;
    let enrollment = read_enrollment_at(&config, "principals.conf", 0)?;
    let principals = parse_enrollments(&enrollment, service_uid)?;
    let run = child_directory(&root, "run", 0)?;
    let socket_dir = child_directory(&run, "ajentic", service_uid)?;
    // Verify the exact directory is still the process-controlled directory.
    // Only its isolated service UID or trusted root can mutate this pathname.
    let _socket_dir = socket_dir;
    let mut entropy = OsEntropy;
    let mut instance = [0u8; AUTHORITY_ID_BYTES];
    entropy.fill(&mut instance)?;
    let mut system = AuthoritySystem::internal_new(
        Box::new(entropy),
        Box::new(OsClock(Instant::now())),
        Policy::default(),
        instance,
        principals,
    );
    let listener = bind_listener()?;
    loop {
        let socket = match net::accept_with(&listener, SocketFlags::CLOEXEC) {
            Ok(socket) => socket,
            Err(Errno::INTR) => continue,
            Err(error) => return Err(ingress_failure(error)),
        };
        let timeout = Some(Duration::from_secs(2));
        if sockopt::set_socket_passcred(&socket, true).is_err()
            || sockopt::set_socket_timeout(&socket, sockopt::Timeout::Recv, timeout).is_err()
            || sockopt::set_socket_timeout(&socket, sockopt::Timeout::Send, timeout).is_err()
        {
            continue;
        }
        let response = match response_for(&mut system, &socket) {
            Ok(value) => value,
            Err(error) => error.code(),
        };
        // Result is a display-only projection; no session token or receipt.
        let _ = net::send(&socket, response.as_bytes(), SendFlags::NOSIGNAL);
    }
}

#[cfg(test)]
mod tests;
