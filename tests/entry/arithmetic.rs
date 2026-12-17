use anything::syntax::parser::{Parser, Syntax};
use syntree::{FlavorDefault, Node};

#[test]
fn test_equal_priority_groups_to_the_left() {
    assert_eq!(query!("1*2-3*4-5*6"), query!("-40"));
    assert_query!("10-2*3-1", 3);
    assert_query!("100/10/2", 5);
    assert_query!("2*3/4*5", 15 / 2);
    assert_eq!(query!("1-2-3"), query!("-4"));
    assert_query!("1+2*3^2-4", 15);
    assert_query!("2*3^2/3", 6);
    assert_query!("2^3^2", 64);
}

#[test]
fn test_cast_applies_to_whole_chain() {
    assert_query!("1km + 2*3m to m", 1006, m);
    assert_query!("2*3m + 1km to m", 1006, m);
}

fn depth(node: Node<'_, Syntax, FlavorDefault>) -> usize {
    let own = usize::from(node.value() == Syntax::OPERATION);
    let inner = node
        .children()
        .skip_tokens()
        .map(depth)
        .max()
        .unwrap_or_default();
    own + inner
}

fn root_kinds(source: &str) -> (Vec<Syntax>, usize) {
    let tree = Parser::new(source).parse_root().unwrap();
    let root = tree.children().skip_tokens().next().unwrap();
    assert_eq!(root.value(), Syntax::OPERATION);
    let kinds = root.children().skip_tokens().map(|n| n.value()).collect();
    (kinds, depth(root))
}

#[test]
fn test_chains_stay_flat() {
    use Syntax::*;

    let (kinds, depth) = root_kinds("1*2-3*4-5*6-7*8");
    assert_eq!(
        kinds,
        [OPERATION, OP_SUB, OPERATION, OP_SUB, OPERATION, OP_SUB, OPERATION]
    );
    assert_eq!(depth, 2);

    let (kinds, depth) = root_kinds("1+2*3^4-5");
    assert_eq!(kinds, [NUMBER, OP_ADD, OPERATION, OP_SUB, NUMBER]);
    assert_eq!(depth, 3);

    let (_, depth) = root_kinds(&format!("{}1", "1*1+".repeat(100)));
    assert_eq!(depth, 2);
}

#[test]
fn test_names_outside_of_ascii() {
    assert_eq!(query!("π"), query!("pi"));
    assert_eq!(query!("2 * τ"), query!("2 * tau"));
    assert_query!("3Ω", 3, Ω);
}
