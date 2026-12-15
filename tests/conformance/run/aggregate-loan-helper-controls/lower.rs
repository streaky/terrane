// Generated deterministically by Terrane <version>.
include!("lower.support.rs");
// Source: case.trn
// Namespace: app
fn empty<TerraneType54>(
    ignored: &String,
) -> terrane_collection_support::List<TerraneType54> {
    let _ = &ignored;
    return terrane_collection_support::List::<TerraneType54>::new(Vec::new());
}
fn select_loan<'loan_arg1: 'loan_result, 'loan_result>(
    ignored: &String,
    retained: &'loan_arg1 String,
) -> terrane_collection_support::List<&'loan_result String> {
    let _ = &ignored;
    return terrane_collection_support::List::<&String>::new(vec![retained]);
}
fn pick<'a>(ignored: &String, retained: &'a String) -> &'a String {
    let _ = &ignored;
    return retained;
}
fn append_loan<'loan_arg0, 'loan_arg1: 'loan_arg0>(
    writer: &mut terrane_collection_support::List<&'loan_arg0 String>,
    item: &'loan_arg1 String,
    ignored: &String,
) {
    let _ = &ignored;
    {
        let __terrane_collection_argument_0 = item;
        writer.append(__terrane_collection_argument_0);
    };
}
fn forward_loan<'loan_arg0, 'loan_arg1: 'loan_arg0>(
    writer: &mut terrane_collection_support::List<&'loan_arg0 String>,
    item: &'loan_arg1 String,
    ignored: &String,
) {
    append_loan(&mut *writer, item, ignored);
}
fn replace_loan<TerraneType54>(
    writer: &mut terrane_collection_support::List<TerraneType54>,
    item: TerraneType54,
) {
    *writer = terrane_collection_support::List::<TerraneType54>::new(vec![item]);
}
fn main() {
    let source: String;
    let loan: &String;
    let empty_result: terrane_collection_support::List<&String>;
    let moved: String;
    let keep: String;
    let discard: String;
    let kept: &String;
    let discarded: &String;
    let selected: terrane_collection_support::List<&String>;
    let moved_discard: String;
    let also_selected: terrane_collection_support::List<&String>;
    let direct: &String;
    let other: String;
    let other_loan: &String;
    let mut bag: terrane_collection_support::List<&String>;
    let writer: &mut terrane_collection_support::List<&String>;
    let moved_other: String;
    let replacement: String;
    let replacement_loan: &String;
    let replacement_writer: &mut terrane_collection_support::List<&String>;
    let moved_replacement: String;
    source = String::from("alpha");
    loan = &source;
    empty_result = empty::<&String>(loan);
    moved = source;
    println!("{}", terrane_scalar_support::scalar_text(&moved));
    println!(
        "{}",
        terrane_scalar_support::scalar_text(&terrane_int_support::Int::from(empty_result
        .length()))
    );
    keep = String::from("keep");
    discard = String::from("discard");
    kept = &keep;
    discarded = &discard;
    selected = {
        let __terrane_shared_argument_0 = kept;
        let __terrane_shared_argument_1 = discarded;
        select_loan(__terrane_shared_argument_1, __terrane_shared_argument_0)
    };
    moved_discard = discard;
    println!(
        "{}", terrane_scalar_support::scalar_text(&* { let __terrane_index =
        __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
        0 /* terrane-site: case.trn:37:21-37:22 */); __terrane_raised(selected
        .get_or_error(__terrane_index), 1 /* terrane-site: case.trn:37:12-37:23 */) })
    );
    println!("{}", terrane_scalar_support::scalar_text(&moved_discard));
    also_selected = {
        let __terrane_shared_argument_0 = kept;
        let __terrane_shared_argument_1 = &String::from("temporary");
        select_loan(__terrane_shared_argument_1, __terrane_shared_argument_0)
    };
    println!(
        "{}", terrane_scalar_support::scalar_text(&* { let __terrane_index =
        __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
        2 /* terrane-site: case.trn:40:26-40:27 */); __terrane_raised(also_selected
        .get_or_error(__terrane_index), 3 /* terrane-site: case.trn:40:12-40:28 */) })
    );
    direct = {
        let __terrane_shared_argument_0 = kept;
        let __terrane_shared_argument_1 = &String::from("temporary");
        pick(__terrane_shared_argument_1, __terrane_shared_argument_0)
    };
    println!("{}", terrane_scalar_support::scalar_text(&* direct));
    other = String::from("ignored");
    other_loan = &other;
    bag = terrane_collection_support::List::<&String>::new(Vec::new());
    writer = &mut bag;
    forward_loan(&mut *writer, kept, other_loan);
    moved_other = other;
    forward_loan(&mut *writer, kept, &String::from("temporary"));
    println!(
        "{}", terrane_scalar_support::scalar_text(&* { let __terrane_index =
        __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
        4 /* terrane-site: case.trn:51:16-51:17 */); __terrane_raised(bag
        .get_or_error(__terrane_index), 5 /* terrane-site: case.trn:51:12-51:18 */) })
    );
    println!("{}", terrane_scalar_support::scalar_text(&moved_other));
    println!(
        "{}", terrane_scalar_support::scalar_text(&* { let __terrane_index =
        __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(1_i128)),
        6 /* terrane-site: case.trn:53:16-53:17 */); __terrane_raised(bag
        .get_or_error(__terrane_index), 7 /* terrane-site: case.trn:53:12-53:18 */) })
    );
    replacement = String::from("replacement");
    replacement_loan = &replacement;
    replacement_writer = &mut bag;
    replace_loan::<&String>(&mut *replacement_writer, replacement_loan);
    println!(
        "{}", terrane_scalar_support::scalar_text(&* { let __terrane_index =
        __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
        8 /* terrane-site: case.trn:59:16-59:17 */); __terrane_raised(bag
        .get_or_error(__terrane_index), 9 /* terrane-site: case.trn:59:12-59:18 */) })
    );
    moved_replacement = replacement;
    println!("{}", terrane_scalar_support::scalar_text(&moved_replacement));
}
