//! IP Helper, ICMP and WLAN queries. None of these need administrator rights.
use std::{
    net::{IpAddr, Ipv4Addr, Ipv6Addr},
    ptr,
};
use windows_sys::Win32::{
    Foundation::*,
    NetworkManagement::{IpHelper::*, Ndis::IfOperStatusUp, WiFi::*},
    Networking::WinSock::{AF_INET, AF_INET6},
};

/// (received, sent, any adapter up) summed over physical adapters, so VPN tunnels are not counted twice.
pub fn interface_totals() -> Option<(u64, u64, bool)> {
    // SAFETY: the table returned by GetIfTable2 holds NumEntries rows and is freed below.
    unsafe {
        let mut table: *mut MIB_IF_TABLE2 = ptr::null_mut();
        if GetIfTable2(&mut table) != NO_ERROR {
            return None;
        }
        let rows = std::slice::from_raw_parts((*table).Table.as_ptr(), (*table).NumEntries as usize);
        let (mut rx, mut tx, mut up) = (0u64, 0u64, false);
        for row in rows {
            let hardware = row.InterfaceAndOperStatusFlags._bitfield & 1 != 0;
            let filter = row.InterfaceAndOperStatusFlags._bitfield & 2 != 0;
            if hardware && !filter && row.OperStatus == IfOperStatusUp {
                rx = rx.saturating_add(row.InOctets);
                tx = tx.saturating_add(row.OutOctets);
                up = true;
            }
        }
        FreeMibTable(table.cast());
        Some((rx, tx, up))
    }
}

#[derive(Clone, PartialEq, Eq, Hash)]
pub struct Endpoint {
    pub udp: bool,
    pub local: IpAddr,
    pub local_port: u16,
    /// None for UDP sockets and listeners: Windows does not expose UDP peers here.
    pub remote: Option<IpAddr>,
    pub remote_port: u16,
    pub pid: u32,
}

fn state_name(state: u32) -> &'static str {
    const NAMES: [&str; 13] = [
        "UNKNOWN", "CLOSED", "LISTEN", "SYN_SENT", "SYN_RECEIVED", "ESTABLISHED", "FIN_WAIT_1", "FIN_WAIT_2",
        "CLOSE_WAIT", "CLOSING", "LAST_ACK", "TIME_WAIT", "DELETE_TCB",
    ];
    NAMES.get(state as usize).copied().unwrap_or("UNKNOWN")
}

fn port(raw: u32) -> u16 {
    u16::from_be(raw as u16)
}

fn v4(raw: u32) -> IpAddr {
    IpAddr::V4(Ipv4Addr::from(raw.to_ne_bytes()))
}

fn table(udp: bool, family: u16) -> Option<Vec<u32>> {
    let mut size = 0u32;
    let mut buf: Vec<u32> = Vec::new();
    // The table can grow between the sizing call and the read, so retry a few times.
    for _ in 0..4 {
        let data = if buf.is_empty() { ptr::null_mut() } else { buf.as_mut_ptr().cast() };
        // SAFETY: `size` describes the capacity of `data` (or zero with a null pointer).
        let status = unsafe {
            if udp {
                GetExtendedUdpTable(data, &mut size, 0, u32::from(family), UDP_TABLE_OWNER_PID, 0)
            } else {
                GetExtendedTcpTable(data, &mut size, 0, u32::from(family), TCP_TABLE_OWNER_PID_ALL, 0)
            }
        };
        match status {
            NO_ERROR if !buf.is_empty() => return Some(buf),
            NO_ERROR | ERROR_INSUFFICIENT_BUFFER => buf = vec![0; (size as usize).div_ceil(4).max(1)],
            _ => return None,
        }
    }
    None
}

macro_rules! each_row {
    ($buf:expr, $table:ty, $row:ident, $body:block) => {
        // SAFETY: the buffer was filled by the API with this table layout; it is 4-byte aligned.
        unsafe {
            let t = $buf.as_ptr() as *const $table;
            let rows = std::slice::from_raw_parts(ptr::addr_of!((*t).table).cast(), (*t).dwNumEntries as usize);
            for $row in rows {
                $body
            }
        }
    };
}

/// Snapshot of TCP connections and UDP sockets with their owning PID and state.
pub fn connections() -> Vec<(Endpoint, &'static str)> {
    let mut out = Vec::new();
    if let Some(b) = table(false, AF_INET) {
        each_row!(b, MIB_TCPTABLE_OWNER_PID, r, {
            let r: &MIB_TCPROW_OWNER_PID = r;
            let listen = r.dwState == 2;
            out.push((
                Endpoint {
                    udp: false,
                    local: v4(r.dwLocalAddr),
                    local_port: port(r.dwLocalPort),
                    remote: (!listen).then(|| v4(r.dwRemoteAddr)),
                    remote_port: if listen { 0 } else { port(r.dwRemotePort) },
                    pid: r.dwOwningPid,
                },
                state_name(r.dwState),
            ));
        });
    }
    if let Some(b) = table(false, AF_INET6) {
        each_row!(b, MIB_TCP6TABLE_OWNER_PID, r, {
            let r: &MIB_TCP6ROW_OWNER_PID = r;
            let listen = r.dwState == 2;
            out.push((
                Endpoint {
                    udp: false,
                    local: IpAddr::V6(Ipv6Addr::from(r.ucLocalAddr)),
                    local_port: port(r.dwLocalPort),
                    remote: (!listen).then(|| IpAddr::V6(Ipv6Addr::from(r.ucRemoteAddr))),
                    remote_port: if listen { 0 } else { port(r.dwRemotePort) },
                    pid: r.dwOwningPid,
                },
                state_name(r.dwState),
            ));
        });
    }
    if let Some(b) = table(true, AF_INET) {
        each_row!(b, MIB_UDPTABLE_OWNER_PID, r, {
            let r: &MIB_UDPROW_OWNER_PID = r;
            out.push((
                Endpoint {
                    udp: true,
                    local: v4(r.dwLocalAddr),
                    local_port: port(r.dwLocalPort),
                    remote: None,
                    remote_port: 0,
                    pid: r.dwOwningPid,
                },
                "OPEN",
            ));
        });
    }
    if let Some(b) = table(true, AF_INET6) {
        each_row!(b, MIB_UDP6TABLE_OWNER_PID, r, {
            let r: &MIB_UDP6ROW_OWNER_PID = r;
            out.push((
                Endpoint {
                    udp: true,
                    local: IpAddr::V6(Ipv6Addr::from(r.ucLocalAddr)),
                    local_port: port(r.dwLocalPort),
                    remote: None,
                    remote_port: 0,
                    pid: r.dwOwningPid,
                },
                "OPEN",
            ));
        });
    }
    out
}

/// One ICMP echo; returns the round-trip time in milliseconds. Blocks up to `timeout_ms`.
pub fn ping(target: Ipv4Addr, timeout_ms: u32) -> Option<f64> {
    // SAFETY: the reply buffer is larger than ICMP_ECHO_REPLY plus the payload and is u64-aligned.
    unsafe {
        let handle = IcmpCreateFile();
        if handle == INVALID_HANDLE_VALUE {
            return None;
        }
        let payload = [0u8; 32];
        let mut reply = [0u64; 32];
        let count = IcmpSendEcho(
            handle,
            u32::from_ne_bytes(target.octets()),
            payload.as_ptr().cast(),
            payload.len() as u16,
            ptr::null(),
            reply.as_mut_ptr().cast(),
            std::mem::size_of_val(&reply) as u32,
            timeout_ms,
        );
        IcmpCloseHandle(handle);
        let echo = &*(reply.as_ptr() as *const ICMP_ECHO_REPLY);
        (count > 0 && echo.Status == 0).then(|| f64::from(echo.RoundTripTime))
    }
}

/// SSID and signal quality (0-100) of the connected Wi-Fi adapter. Recent Windows versions
/// require location access for this; None is returned when denied.
pub fn wifi() -> Option<(String, u32)> {
    // SAFETY: every buffer returned by the WLAN API is bounds-described and freed.
    unsafe {
        let (mut version, mut handle) = (0u32, ptr::null_mut());
        if WlanOpenHandle(2, ptr::null(), &mut version, &mut handle) != 0 {
            return None;
        }
        let mut result = None;
        let mut list: *mut WLAN_INTERFACE_INFO_LIST = ptr::null_mut();
        if WlanEnumInterfaces(handle, ptr::null(), &mut list) == 0 {
            let interfaces = std::slice::from_raw_parts(
                ptr::addr_of!((*list).InterfaceInfo).cast::<WLAN_INTERFACE_INFO>(),
                (*list).dwNumberOfItems as usize,
            );
            for interface in interfaces {
                let mut size = 0u32;
                let mut data: *mut std::ffi::c_void = ptr::null_mut();
                if WlanQueryInterface(
                    handle,
                    &interface.InterfaceGuid,
                    wlan_intf_opcode_current_connection,
                    ptr::null(),
                    &mut size,
                    &mut data,
                    ptr::null_mut(),
                ) == 0
                {
                    let a = &*(data as *const WLAN_CONNECTION_ATTRIBUTES);
                    let ssid = &a.wlanAssociationAttributes.dot11Ssid;
                    let len = (ssid.uSSIDLength as usize).min(ssid.ucSSID.len());
                    result = Some((
                        String::from_utf8_lossy(&ssid.ucSSID[..len]).into_owned(),
                        a.wlanAssociationAttributes.wlanSignalQuality,
                    ));
                    WlanFreeMemory(data);
                    break;
                }
            }
            WlanFreeMemory(list.cast());
        }
        WlanCloseHandle(handle, ptr::null());
        result
    }
}
