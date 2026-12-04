#![cfg(feature = "cantrip")]
use mtgish_ast::{cantrip, ir::*, lower, mtg_types::OracleCard, validate};

fn card(name: &str) -> Card {
    let source: OracleCard = ron::from_str(include_str!("fixtures/captured_replacements.ronl")
        .lines().find(|line| line.contains(&format!("Name: {name:?}"))).unwrap()).unwrap();
    lower::card(&source).unwrap()
}

#[test]
fn old_targets_retain_the_makers_x_gap() {
    cantrip::planned::without_features(&["captured-replacement-values"], || {
        let gaps = cantrip::gaps(&card("Aladdin's Lamp"));
        assert!(gaps.iter().any(|g| g.feature == "the X of the ability that made a replacement effect"), "{gaps:?}");
    });
}

#[test]
fn lamp_captures_x_at_creation_and_passes_it_to_the_waiting_callbacks() {
    let (legacy, current) = replacement_profiles(&card("Aladdin's Lamp"));
    assert!(legacy.contains("captured_granted_replacement("), "{legacy}");
    assert!(legacy.contains("CapturedReplacementCallbacks"), "{legacy}");
    assert!(legacy.contains("created_x: u32"), "{legacy}");
    assert!(current.contains("granted_replacement("), "{current}");
    assert!(current.contains(".show_captured_value()"), "{current}");
    assert!(current.contains("let created_x ="), "{current}");
    assert!(current.contains("i64::from(item.x)"), "{current}");
    for code in [&legacy, &current] {
        assert!(code.contains(".show_captured_value()"), "{code}");
        assert!(!code.contains("q.obj(asker.source).x"), "{code}");
        assert!(!code.contains("Purpose::ChooseAsEnters"), "{code}");
        assert!(code.contains("Purpose::Choose,"), "{code}");
    }
}

fn replacement_profiles(card: &Card) -> (String, String) {
    cantrip::planned::with_additional_features(&["captured-replacement-values"], || {
        validate::card(card).unwrap();
        let legacy = cantrip::planned::without_features(&["replacement-rule-payload"], || cantrip::module(card)).unwrap();
        let current = cantrip::planned::with_additional_features(&["replacement-rule-payload"], || cantrip::module(card)).unwrap();
        for code in [&legacy, &current] {
            syn::parse_file(code).unwrap();
            assert!(!code.contains("planned!"), "{code}");
        }
        assert!(legacy.contains("EffectKind::CapturedReplacementRule"), "{legacy}");
        assert!(legacy.contains("i64::from(created_x)"), "{legacy}");
        assert!(current.contains("EffectKind::ReplacementRule"), "{current}");
        assert!(current.contains("value: created_x, player: None"), "{current}");
        assert!(current.contains("i64::from(q.replacement_value())"), "{current}");
        (legacy, current)
    })
}

#[test]
fn damage_replacement_uses_the_same_capture_contract() {
    let mut card = card("Taii Wakeen, Perfect Shot");
    card.abilities.retain(|a| matches!(a, Ability::Activated { .. }));
    replacement_profiles(&card);
}
