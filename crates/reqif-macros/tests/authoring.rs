reqif_macros::requirements!(r"not even TOML",);
reqif_macros::requirements! { r###"arbitrary project schema"### }
reqif_macros::requirements![r"also empty expansion"];

#[reqif_macros::wrapper(covers)]
macro_rules! covered_test {
    (covers = $literal:literal; $($item:item)*) => {
        reqif_macros::requirements!($literal);
        $($item)*
    };
}

covered_test! {
    covers = r#"project-specific objects"#;
    #[test]
    fn generated_test_runs() {
        reqif_macros::requirements!(r"nested marker");
        assert_eq!(Example::value(), 42);
    }
}

struct Example;

#[reqif_macros::wrapper(requirements)]
macro_rules! documented_impl {
    (requirements = $literal:literal; $($item:item)*) => { $($item)* };
}

documented_impl! {
    requirements = r"intentionally discarded by expansion";
    impl Example {
        fn value() -> usize { 42 }
    }
}

covered_test! { covers = r"no items"; }
