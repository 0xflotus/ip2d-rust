use ip2d::{to_integer, to_str};

#[test]
fn round_trip_across_address_boundaries() {
    for value in [
        0,
        1,
        u32::MAX as u128,
        u32::MAX as u128 + 1,
        1 << 127,
        u128::MAX,
    ] {
        for force_v6 in [false, true] {
            let address = to_str(value, force_v6);
            assert_eq!(to_integer(&address).unwrap(), value, "{address}");
        }
    }
}

#[test]
fn ipv6_output_can_be_forced_for_small_values() {
    assert_eq!(to_str(0, false), "0.0.0.0");
    assert_eq!(to_str(0, true), "::");
    assert_eq!(to_str(1, true), "::1");
    assert_eq!(to_str(1 << 32, false), "::1:0:0");
    assert_eq!(
        to_str(u128::MAX, false),
        "ffff:ffff:ffff:ffff:ffff:ffff:ffff:ffff"
    );
}

#[test]
fn mapped_ipv4_preserves_the_prefix_when_ipv6_is_requested() {
    let mapped = to_integer("::ffff:192.0.2.1").unwrap();
    assert_eq!(mapped, 0xffff_c000_0201);
    assert_eq!(to_str(mapped, false), "192.0.2.1");
    assert_eq!(to_str(mapped, true), "::ffff:192.0.2.1");
}

#[test]
fn reject_partial_addresses_and_trailing_data() {
    for invalid in [
        "",
        "127.0.0",
        "1.2.3.4:80",
        "1.2.3.4/24",
        "[::1]",
        "::10000",
        "::ffff:192.0.2.256",
    ] {
        assert!(to_integer(invalid).is_err(), "accepted {invalid:?}");
    }
}
