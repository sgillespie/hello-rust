#[derive(Debug)]
enum IpAddr {
    V4(Ipv4Addr),
    V6(Ipv6Addr),
}

#[derive(Debug)]
#[allow(unused)]
struct Ipv4Addr(u8, u8, u8, u8);

#[derive(Debug)]
#[allow(unused)]
struct Ipv6Addr(String);

fn main() {
    let home = &IpAddr::V4(Ipv4Addr(127, 0, 0, 1));
    let loopback = &IpAddr::V6(Ipv6Addr(String::from("::1")));
    let broadcast = &IpAddr::V4(Ipv4Addr(255, 255, 255, 255));

    if let IpAddr::V6(home_addr) = home {
        println!("ipv4: {:?}", home_addr);
    } else {
        println!("Unexpected IP kind: {home:?}");
    }

    if let IpAddr::V6(loopback_address) = loopback {
        println!("ipv6: {:?}", loopback_address);
    } else {
        println!("Unexpected IP kind: {loopback:?}");
    }

    if let IpAddr::V4(broadcast_addr) = broadcast {
        println!("ipv4: {:?}", broadcast_addr);
    } else {
        println!("Unepxected IP kind: {broadcast:?}");
    }

    println!("home is loopback: {}", is_loopback(home));
    println!("loopback is loopback: {}", is_loopback(loopback));
    println!("broadcast is loopback: {}", is_loopback(broadcast));
}

fn is_loopback(ip: &IpAddr) -> bool {
    match ip {
        IpAddr::V4(Ipv4Addr(127, 0, 0, 1)) => true,
        IpAddr::V6(Ipv6Addr(str)) => str == "::1",
        _ => false,
    }
}
