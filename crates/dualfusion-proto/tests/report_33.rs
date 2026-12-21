use dualfusion_proto::{
    OutputState47,
    bt_audio::{BtAudioConfig, write_bt_report_33},
};

#[test]
fn padded_state_and_haptics_fit_one_logical_report() {
    let state = OutputState47(std::array::from_fn(|i| i as u8));
    let haptics = std::array::from_fn(|i| i as u8);
    let mut buf = [255; 206];
    write_bt_report_33(
        0x12,
        BtAudioConfig {
            duplex_mic: true,
            ..Default::default()
        },
        &haptics,
        &state,
        &mut buf,
    );
    assert_eq!(
        buf[..13],
        [0x33, 0x20, 0x91, 7, 0xff, 0, 0, 0, 0, 0x20, 0x12, 0x90, 63]
    );
    assert_eq!(buf[13..60], state.0);
    assert_eq!(buf[60..76], [0; 16]);
    assert_eq!(buf[76..78], [0x92, 64]);
    assert_eq!(buf[78..142], haptics);
    assert_eq!(buf[142..202], [0; 60]);
    // Independent Python zlib.crc32 of the 0xa2 prefix and fixture.
    assert_eq!(buf[202..], [0x19, 0x54, 0x26, 0x20]);
}
