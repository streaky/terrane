// Generated deterministically by Terrane <version>.
include!("lower.support.rs");
// Source: case.trn
// Namespace: mixed-value-reference-sequence
fn main() {
    let numbers: std::sync::Arc<
        TerraneSharedCell<terrane_collection_support::List<terrane_int_support::Int>>,
    >;
    let number_snapshot: terrane_collection_support::List<terrane_int_support::Int>;
    let number_owner: std::sync::Arc<
        TerraneSharedCell<terrane_collection_support::List<terrane_int_support::Int>>,
    >;
    let number_observer: std::sync::Weak<
        TerraneSharedCell<terrane_collection_support::List<terrane_int_support::Int>>,
    >;
    let words: std::sync::Arc<
        TerraneSharedCell<terrane_collection_support::List<String>>,
    >;
    let word_snapshot: terrane_collection_support::List<String>;
    let word_owner: std::sync::Arc<
        TerraneSharedCell<terrane_collection_support::List<String>>,
    >;
    let word_observer: std::sync::Weak<
        TerraneSharedCell<terrane_collection_support::List<String>>,
    >;
    numbers = std::sync::Arc::new(
        TerraneSharedCell::new(
            terrane_collection_support::List::<
                terrane_int_support::Int,
            >::new(vec![terrane_int_support::Int::from(1_i128)]),
        ),
    );
    number_snapshot = {
        let __terrane_value = numbers.lock().expect("reference lock poisoned").clone();
        __terrane_value
    }
        .clone();
    {
        let __terrane_owner_0 = numbers.clone();
        let __terrane_collection_argument_0 = terrane_int_support::Int::from(2_i128);
        __terrane_owner_0
            .lock()
            .expect("reference lock poisoned")
            .append(__terrane_collection_argument_0);
    };
    number_owner = numbers.clone();
    number_observer = std::sync::Arc::downgrade(&numbers.clone());
    {
        let __terrane_owner_1 = number_owner.clone();
        let __terrane_collection_argument_0 = terrane_int_support::Int::from(3_i128);
        __terrane_owner_1
            .lock()
            .expect("shared reference lock poisoned")
            .append(__terrane_collection_argument_0);
    };
    println!(
        "{}{}{}",
        terrane_scalar_support::scalar_text(&terrane_int_support::Int::from(number_snapshot
        .length())), terrane_scalar_support::scalar_text(&{ let __terrane_owner_2 =
        &numbers; let __terrane_read_guard_3 = __terrane_owner_2.lock()
        .expect("reference lock poisoned");
        terrane_int_support::Int::from(__terrane_read_guard_3.length()) }),
        terrane_scalar_support::scalar_text(&{ let __terrane_owner_4 = (&number_observer)
        .upgrade().expect("reference expired"); let __terrane_read_guard_5 =
        __terrane_owner_4.lock().expect("reference lock poisoned");
        terrane_int_support::Int::from(__terrane_read_guard_5.length()) })
    );
    words = std::sync::Arc::new(
        TerraneSharedCell::new(
            terrane_collection_support::List::<String>::new(vec![String::from("a")]),
        ),
    );
    word_snapshot = {
        let __terrane_value = words.lock().expect("reference lock poisoned").clone();
        __terrane_value
    }
        .clone();
    {
        let __terrane_owner_6 = words.clone();
        let __terrane_collection_argument_0 = String::from("b");
        __terrane_owner_6
            .lock()
            .expect("reference lock poisoned")
            .append(__terrane_collection_argument_0);
    };
    word_owner = words.clone();
    word_observer = std::sync::Arc::downgrade(&words.clone());
    {
        let __terrane_owner_7 = word_owner.clone();
        let __terrane_collection_argument_0 = String::from("c");
        __terrane_owner_7
            .lock()
            .expect("shared reference lock poisoned")
            .append(__terrane_collection_argument_0);
    };
    println!(
        "{}{}{}", terrane_scalar_support::scalar_text(&{ let __terrane_index =
        __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
        0 /* terrane-site: case.trn:20:24-20:25 */); __terrane_raised(word_snapshot
        .get_or_error(__terrane_index), 1 /* terrane-site: case.trn:20:10-20:26 */)
        }), terrane_scalar_support::scalar_text(&{ let __terrane_owner_8 = &words; { let
        __terrane_index =
        __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(1_i128)),
        2 /* terrane-site: case.trn:20:34-20:35 */);
        __terrane_raised(__terrane_owner_8.lock().expect("reference lock poisoned")
        .get_or_error(__terrane_index), 3 /* terrane-site: case.trn:20:28-20:36 */) }
        }), terrane_scalar_support::scalar_text(&{ let __terrane_owner_9 =
        (&word_observer).upgrade().expect("reference expired"); { let __terrane_index =
        __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(2_i128)),
        4 /* terrane-site: case.trn:20:52-20:53 */);
        __terrane_raised(__terrane_owner_9.lock().expect("reference lock poisoned")
        .get_or_error(__terrane_index), 5 /* terrane-site: case.trn:20:38-20:54 */) }
        })
    );
}
