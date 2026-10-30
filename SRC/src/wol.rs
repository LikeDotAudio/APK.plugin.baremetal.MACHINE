// Part of the APK.audio project — http://APK.audio — made by Anthony Kuzub
// MIT Licence. Free, for everyone, for ever. Full text in LICENSE at the root.
//! Wake-on-LAN: six 0xFF and the MAC sixteen times, as one UDP broadcast.

use std::net::UdpSocket;

/// The magic packet for `mac` (`aa:bb:cc:dd:ee:ff`), or `None` for anything else.
pub fn magic_packet(mac: &str) -> Option<Vec<u8>> {
    let bytes: Vec<u8> = mac.split(':').map(|p| u8::from_str_radix(p, 16)).collect::<Result<_, _>>().ok()?;
    if bytes.len() != 6 || mac.split(':').any(|p| p.len() != 2) {
        return None;
    }
    let mut packet = vec![0xFF; 6];
    for _ in 0..16 {
        packet.extend_from_slice(&bytes);
    }
    Some(packet)
}

/// Send it. `target` is `address:port` from config.ini (`wol_target`).
pub fn send(mac: &str, target: &str) -> Result<(), String> {
    let packet = magic_packet(mac).ok_or(format!("{mac} is not a MAC"))?;
    let socket = UdpSocket::bind("0.0.0.0:0").map_err(|e| format!("bind: {e}"))?;
    socket.set_broadcast(true).map_err(|e| format!("broadcast: {e}"))?;
    socket.send_to(&packet, target).map_err(|e| format!("send to {target}: {e}"))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_packet_is_102_bytes_of_the_documented_shape() {
        let p = magic_packet("AA:bb:cc:00:11:22").unwrap();
        assert_eq!(p.len(), 102);
        assert_eq!(&p[..6], &[0xFF; 6]);
        assert_eq!(&p[6..12], &[0xAA, 0xBB, 0xCC, 0x00, 0x11, 0x22]);
        assert_eq!(&p[96..], &[0xAA, 0xBB, 0xCC, 0x00, 0x11, 0x22]);
    }

    #[test]
    fn not_a_mac_is_no_packet() {
        assert_eq!(magic_packet("192.168.1.20"), None);
        assert_eq!(magic_packet("aa:bb:cc:00:11"), None);
        assert_eq!(magic_packet("aaa:bb:cc:00:11:2"), None);
    }

    #[test]
    fn sending_to_loopback_works() {
        // A real socket, to a port nothing listens on, on loopback only.
        assert!(send("aa:bb:cc:00:11:22", "127.0.0.1:9").is_ok());
    }
}
