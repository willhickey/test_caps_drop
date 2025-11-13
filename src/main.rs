        use caps::{
            CapSet,
            Capability::{CAP_BPF, CAP_NET_ADMIN, CAP_NET_RAW, CAP_PERFMON},
        };

fn main() {
    println!("Hello, world!");

    // switch to higher caps while we setup XDP. We assume that an error in
    // this function is irrecoverable so we don't try to drop on errors.
    for cap in [CAP_NET_ADMIN, CAP_NET_RAW, CAP_BPF, CAP_PERFMON] {
        caps::raise(None, CapSet::Effective, cap)
            .map_err(|e| format!("failed to raise {cap:?} capability: {e}"))?;
    }

    // let dev = Arc::new(if let Some(interface) = config.interface {
    //     NetworkDevice::new(interface).unwrap()
    // } else {
    //     NetworkDevice::new_from_default_route().unwrap()
    // });

    // let ebpf = if config.zero_copy {
    //     Some(load_xdp_program(&dev).map_err(|e| format!("failed to attach xdp program: {e}"))?)
    // } else {
    //     None
    // };

    for cap in [CAP_NET_ADMIN, CAP_NET_RAW, CAP_BPF, CAP_PERFMON] {
        caps::drop(None, CapSet::Effective, cap).unwrap();
    }


}
