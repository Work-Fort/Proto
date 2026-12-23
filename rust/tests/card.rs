//! Sharkfin's cards: the JSON samples keep their bytes, except for
//! whole numbers in open documents.

use workfort_proto::wire::{from_wire_json, to_wire_json};
use workfort_proto::workfort::sharkfin::v1::{A2uiCardAction, CardUpdated};

#[test]
fn card_updated_round_trips() {
    for (raw, revision, closed) in [
        (
            include_str!("../../samples/sharkfin/v1/card_updated.json"),
            2,
            false,
        ),
        (
            include_str!("../../samples/sharkfin/v1/card_updated_closed.json"),
            3,
            true,
        ),
    ] {
        let msg: CardUpdated = from_wire_json(raw).unwrap();
        assert_eq!(
            (msg.message_id, msg.seq, msg.revision, msg.closed),
            (4821, 12, revision, closed)
        );
        assert_eq!(msg.card.as_ref().unwrap().surface_id, "main");
        // pbjson writes whole numbers in open documents as floats. That is the
        // only difference.
        let got = to_wire_json(&msg).unwrap();
        assert_eq!(
            got.replace(r#""weight":2.0"#, r#""weight":2"#),
            raw.trim_end()
        );
    }
}

#[test]
fn card_action_keeps_its_bytes() {
    let raw = include_str!("../../samples/sharkfin/v1/a2ui_card_action.json");
    let msg: A2uiCardAction = from_wire_json(raw).unwrap();
    assert_eq!((msg.action_id, msg.text.as_str()), (17, "fixed"));
    assert_eq!(to_wire_json(&msg).unwrap(), raw.trim_end());
}
