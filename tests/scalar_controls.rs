//! Set `V4L2_CONTROL_DEVICE` to a dedicated, freshly initialized vivid capture
//! node and run this test target with `--ignored --nocapture`.

use std::io;

use linux_video_capture::{
    control::{Description, MenuItem, Type, Value},
    Device,
};

#[test]
#[ignore = "requires a freshly initialized Linux vivid capture device"]
fn reads_integer_menu_index() -> io::Result<()> {
    let (device, menu) = vivid_control(Type::IntegerMenu, "Integer Menu")?;
    let items = menu.items.as_deref().expect("integer menu entries");
    assert!(items
        .iter()
        .any(|(index, item)| *index == 4 && matches!(item, MenuItem::Value(5))));
    assert_eq!(menu.default, 4);

    let current = device.control(&menu);
    println!("integer menu index=4 item=5, readback={current:?}");
    assert_eq!(current?.value, Value::Integer(4));
    Ok(())
}

#[test]
#[ignore = "requires a freshly initialized Linux vivid capture device"]
fn reads_bitmask_with_high_bit_set() -> io::Result<()> {
    let (device, mask) = vivid_control(Type::Bitmask, "Bitmask")?;
    let expected = 0x8000_2000;
    assert_eq!(mask.default, expected);

    let current = device.control(&mask);
    println!("bitmask expected={expected:#010x}, readback={current:?}");
    assert_eq!(current?.value, Value::Integer(expected));
    Ok(())
}

fn vivid_control(typ: Type, name: &str) -> io::Result<(Device, Description)> {
    let path = std::env::var_os("V4L2_CONTROL_DEVICE").expect("set V4L2_CONTROL_DEVICE");
    let device = Device::with_path(path)?;
    assert_eq!(device.query_caps()?.driver, "vivid");
    let control = device
        .query_controls()?
        .into_iter()
        .find(|control| control.typ == typ && control.name == name)
        .expect("vivid test control");
    Ok((device, control))
}
