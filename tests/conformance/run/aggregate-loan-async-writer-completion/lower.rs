// Generated deterministically by Terrane <version>.
include!("lower.support.rs");
// Source: case.trn
// Namespace: async-writer
async fn store_shared<'loan_arg0, 'loan_arg2: 'loan_arg0>(
    dst: std::sync::Arc<
        TerraneSharedCell<terrane_collection_support::List<&'loan_arg0 String>>,
    >,
    note: &String,
    value: &'loan_arg2 String,
) {
    println!("{}", terrane_scalar_support::scalar_text(&* note));
    {
        let __terrane_owner_0 = dst.clone();
        let __terrane_collection_argument_0 = value;
        __terrane_owner_0
            .lock()
            .expect("shared reference lock poisoned")
            .append(__terrane_collection_argument_0);
    };
}
async fn store_mutable<'loan_arg0, 'loan_arg2: 'loan_arg0>(
    dst: &mut terrane_collection_support::List<&'loan_arg0 String>,
    note: &String,
    value: &'loan_arg2 String,
) {
    println!("{}", terrane_scalar_support::scalar_text(&* note));
    {
        let __terrane_collection_argument_0 = value;
        dst.append(__terrane_collection_argument_0);
    };
}
async fn forward_mutable<'loan_arg0, 'loan_arg2: 'loan_arg0>(
    dst: &mut terrane_collection_support::List<&'loan_arg0 String>,
    note: &String,
    value: &'loan_arg2 String,
) {
    let pending;
    pending = store_mutable(&mut *dst, note, value);
    __terrane_await(pending).await;
}
fn main() {
    __terrane_run(async move {
        let first: String;
        let before: String;
        let direct: std::sync::Arc<
            TerraneSharedCell<terrane_collection_support::List<&String>>,
        >;
        let second: String;
        let shared_note: String;
        let shared_list: std::sync::Arc<
            TerraneSharedCell<terrane_collection_support::List<&String>>,
        >;
        let shared_writer: std::sync::Arc<
            dyn for<'run, 'loan, 'arg0, 'arg2> Fn(
                std::sync::Arc<
                    TerraneSharedCell<terrane_collection_support::List<&'arg0 String>>,
                >,
                &'run String,
                &'arg2 String,
                Option<
                    (&'run &'loan (), &'run &'arg0 (), &'run &'arg2 (), &'arg0 &'arg2 ()),
                >,
            ) -> std::pin::Pin<Box<dyn Future<Output = ()> + 'run>> + Send + Sync,
        >;
        let shared_task;
        let transferred_task;
        let third: String;
        let mutable_note: String;
        let mut mutable_list: terrane_collection_support::List<&String>;
        let fourth: String;
        let alias_note: String;
        let mut alias_list: terrane_collection_support::List<&String>;
        let mutable_writer: std::sync::Arc<
            dyn for<'run, 'loan, 'arg0, 'arg2> Fn(
                &'run mut terrane_collection_support::List<&'arg0 String>,
                &'run String,
                &'arg2 String,
                Option<
                    (&'run &'loan (), &'run &'arg0 (), &'run &'arg2 (), &'arg0 &'arg2 ()),
                >,
            ) -> std::pin::Pin<Box<dyn Future<Output = ()> + 'run>> + Send + Sync,
        >;
        first = String::from("shared direct");
        before = String::from("before shared effect");
        direct = std::sync::Arc::new(
            TerraneSharedCell::new(
                terrane_collection_support::List::<&String>::new(Vec::new()),
            ),
        );
        __terrane_await(store_shared(direct.clone(), &before, &first)).await;
        println!("{}", terrane_scalar_support::scalar_text(&before));
        println!(
            "{}", terrane_scalar_support::scalar_text(&* { let __terrane_owner_1 =
            &direct; { let __terrane_index =
            __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
            0 /* terrane-site: case.trn:22:19-22:20 */);
            __terrane_raised(__terrane_owner_1.lock().expect("reference lock poisoned")
            .get_or_error(__terrane_index), 1 /* terrane-site: case.trn:22:12-22:21 */) } })
        );
        println!("{}", terrane_scalar_support::scalar_text(&first));
        second = String::from("shared alias");
        shared_note = String::from("before shared alias effect");
        shared_list = std::sync::Arc::new(
            TerraneSharedCell::new(
                terrane_collection_support::List::<&String>::new(Vec::new()),
            ),
        );
        shared_writer = {
            let __terrane_callable: std::sync::Arc<
                dyn for<'run, 'loan, 'arg0, 'arg2> Fn(
                    std::sync::Arc<
                        TerraneSharedCell<
                            terrane_collection_support::List<&'arg0 String>,
                        >,
                    >,
                    &'run String,
                    &'arg2 String,
                    Option<
                        (
                            &'run &'loan (),
                            &'run &'arg0 (),
                            &'run &'arg2 (),
                            &'arg0 &'arg2 (),
                        ),
                    >,
                ) -> std::pin::Pin<Box<dyn Future<Output = ()> + 'run>> + Send + Sync,
            > = std::sync::Arc::new(move |argument_0, argument_1, argument_2, _| {
                Box::pin(store_shared(argument_0, argument_1, argument_2)) as _
            });
            __terrane_callable
        };
        shared_task = shared_writer(shared_list.clone(), &shared_note, &second, None);
        transferred_task = shared_task;
        __terrane_await(transferred_task).await;
        println!("{}", terrane_scalar_support::scalar_text(&shared_note));
        println!(
            "{}", terrane_scalar_support::scalar_text(&* { let __terrane_owner_2 =
            &shared_list; { let __terrane_index =
            __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
            2 /* terrane-site: case.trn:33:24-33:25 */);
            __terrane_raised(__terrane_owner_2.lock().expect("reference lock poisoned")
            .get_or_error(__terrane_index), 3 /* terrane-site: case.trn:33:12-33:26 */) } })
        );
        println!("{}", terrane_scalar_support::scalar_text(&second));
        third = String::from("mutable direct");
        mutable_note = String::from("before mutable effect");
        mutable_list = terrane_collection_support::List::<&String>::new(Vec::new());
        __terrane_await(forward_mutable(&mut mutable_list, &mutable_note, &third)).await;
        println!("{}", terrane_scalar_support::scalar_text(&mutable_note));
        println!(
            "{}", terrane_scalar_support::scalar_text(&* { let __terrane_index =
            __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
            4 /* terrane-site: case.trn:41:25-41:26 */); __terrane_raised(mutable_list
            .get_or_error(__terrane_index), 5 /* terrane-site: case.trn:41:12-41:27 */) })
        );
        println!("{}", terrane_scalar_support::scalar_text(&third));
        fourth = String::from("mutable alias");
        alias_note = String::from("before mutable alias effect");
        alias_list = terrane_collection_support::List::<&String>::new(Vec::new());
        mutable_writer = {
            let __terrane_callable: std::sync::Arc<
                dyn for<'run, 'loan, 'arg0, 'arg2> Fn(
                    &'run mut terrane_collection_support::List<&'arg0 String>,
                    &'run String,
                    &'arg2 String,
                    Option<
                        (
                            &'run &'loan (),
                            &'run &'arg0 (),
                            &'run &'arg2 (),
                            &'arg0 &'arg2 (),
                        ),
                    >,
                ) -> std::pin::Pin<Box<dyn Future<Output = ()> + 'run>> + Send + Sync,
            > = std::sync::Arc::new(move |argument_0, argument_1, argument_2, _| {
                Box::pin(store_mutable(argument_0, argument_1, argument_2)) as _
            });
            __terrane_callable
        };
        __terrane_await(mutable_writer(&mut alias_list, &alias_note, &fourth, None))
            .await;
        println!("{}", terrane_scalar_support::scalar_text(&alias_note));
        println!(
            "{}", terrane_scalar_support::scalar_text(&* { let __terrane_index =
            __terrane_raised(terrane_collection_support::index_from_int(&terrane_int_support::Int::from(0_i128)),
            6 /* terrane-site: case.trn:50:23-50:24 */); __terrane_raised(alias_list
            .get_or_error(__terrane_index), 7 /* terrane-site: case.trn:50:12-50:25 */) })
        );
        println!("{}", terrane_scalar_support::scalar_text(&fourth));
    });
}
