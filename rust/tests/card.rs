//! Sharkfin's cards: the JSON samples decode to the expected messages, and
//! encoding and decoding again gives an equal message.

use workfort_proto::wire::{from_wire_json, to_wire_json};
use workfort_proto::workfort::sharkfin::v1::{A2uiCardAction, CardUpdated};

/// Above 2^53, where a JSON number read as a float would lose digits.
const BIG: i64 = (1 << 53) + 1;

#[test]
fn card_updated_decodes_and_round_trips() {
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
        let card = msg.card.clone().unwrap();
        assert_eq!(
            (card.surface_id.as_str(), card.revision),
            ("main", revision)
        );
        assert_eq!(card.messages.as_ref().unwrap().values.len(), 1);
        assert_eq!(
            msg,
            CardUpdated {
                card: Some(card),
                channel: "design".into(),
                channel_type: "channel".into(),
                channel_uuid: "0b7e1a52-2c1d-4c39-9d0e-3f5f2f6c1a10".into(),
                closed,
                message_id: 4821,
                revision,
                seq: 12,
                updated_at: "2026-12-20T15:21:58Z".into(),
            }
        );
        let back: CardUpdated = from_wire_json(&to_wire_json(&msg).unwrap()).unwrap();
        assert_eq!(back, msg);
    }
}

#[test]
fn card_action_decodes_and_round_trips() {
    let raw = include_str!("../../samples/sharkfin/v1/a2ui_card_action.json");
    let msg: A2uiCardAction = from_wire_json(raw).unwrap();
    assert_eq!(
        msg,
        A2uiCardAction {
            action_id: 17,
            message_id: 4821,
            name: "approve".into(),
            revision: 2,
            seq: 12,
            text: "fixed".into(),
        }
    );
    let back: A2uiCardAction = from_wire_json(&to_wire_json(&msg).unwrap()).unwrap();
    assert_eq!(back, msg);
}

#[test]
fn card_ids_keep_all_64_bits() {
    let updated = CardUpdated {
        message_id: BIG,
        seq: BIG + 1,
        ..Default::default()
    };
    let back: CardUpdated = from_wire_json(&to_wire_json(&updated).unwrap()).unwrap();
    assert_eq!(back, updated);

    let action = A2uiCardAction {
        action_id: BIG,
        message_id: BIG + 1,
        seq: BIG + 2,
        ..Default::default()
    };
    let back: A2uiCardAction = from_wire_json(&to_wire_json(&action).unwrap()).unwrap();
    assert_eq!(back, action);
}
