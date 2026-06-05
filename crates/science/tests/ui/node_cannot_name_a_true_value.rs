// AC-P2-04 anti-omniscience: a knowledge-graph model object (a `Node`) has NO slot that can name a
// true reservoir value — every field is an integer id or a closed qualitative enum. Adding a
// `true_value: f64` field to a `Node::Live` literal does NOT compile (no such field exists), proving
// the model object structurally cannot hold an omniscient true value.
fn main() {
    let _node = ages_world::Node::Live {
        content_key: ages_world::ContentKey::default(),
        band: ages_world::QualBand::Strong,
        sign: ages_world::QualSign::Positive,
        confirmation: ages_world::ConfirmationState::Confirmed,
        institutional_breadth: ages_world::CollapseTag::High,
        infrastructure_dependence: ages_world::CollapseTag::Low,
        true_value: 5.0_f64, // ERROR: Node::Live has no field `true_value` (no true-value slot exists)
    };
}
