use ram_core::model::{Account, CounterDisplay};

#[test]
fn visibility_is_local_to_each_account_and_preserves_legacy_readings() {
    let mut a: Account =
        serde_json::from_str(r#"{"id":1,"rogue":{"lives":3,"days":11,"at":12345}}"#).unwrap();
    assert_eq!(a.counter_display, CounterDisplay::Follow);
    let reading = a.rogue.clone();
    let mut b = Account {
        id: 2,
        ..Default::default()
    };
    a.counter_display = CounterDisplay::Hide;
    b.counter_display = CounterDisplay::Show;
    let encoded = serde_json::to_vec(&[a, b]).unwrap();
    let saved: Vec<Account> = serde_json::from_slice(&encoded).unwrap();
    assert_eq!(saved[0].counter_display, CounterDisplay::Hide);
    assert_eq!(saved[1].counter_display, CounterDisplay::Show);
    assert_eq!(saved[0].rogue, reading);
    assert_eq!(saved[1].rogue, None);
}
