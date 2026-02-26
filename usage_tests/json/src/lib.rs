use std::rc::Rc;

use fuzzcheck::mutators::grammar::{
    Grammar, alternation, concatenation, literal, recurse, recursive, regex, repetition,
};

pub fn make_grammar() -> Rc<Grammar> {
    recursive(|json| {
        alternation([
            regex("null"),
            alternation([regex("true"), regex("false")]),
            concatenation([regex("[1-9]"), repetition(regex("[0-9]"), 0..=100)]),
            concatenation([literal('"'), regex("[a-z]*"), literal('"')]),
            // lists
            concatenation([
                literal('['),
                repetition(
                    concatenation([
                        recurse(json),
                        repetition(concatenation([literal(','), recurse(json)]), 0..=100),
                    ]),
                    0..=1,
                ),
                literal(']'),
            ]),
            // objects
            concatenation([
                literal('{'),
                repetition(
                    concatenation([
                        literal('"'),
                        regex("[a-z]+"),
                        literal('"'),
                        literal(':'),
                        recurse(json),
                        repetition(
                            concatenation([
                                literal(','),
                                literal('"'),
                                regex("[a-z]+"),
                                literal('"'),
                                literal(':'),
                                recurse(json),
                            ]),
                            0..=100,
                        ),
                    ]),
                    0..=1,
                ),
                literal('}'),
            ]),
        ])
    })
}

pub fn run_test(ast: &fuzzcheck::mutators::grammar::AST) {
    let input = ast.to_string();

    let value: serde_json::Value = match serde_json::from_str(&input) {
        Ok(t) => t,
        Err(_) => return,
    };

    let hit: bool = value
        .as_object()
        .and_then(|obj| {
            obj.get("abc").and_then(|value| {
                value.as_array().and_then(|array| {
                    array.get(3).and_then(|third| {
                        third.as_object().and_then(|n| {
                            if !n.iter().filter(|x| x.0.starts_with("def")).next().is_some() {
                                return None;
                            }
                            n.get("def")
                                .and_then(|item| item.as_number().and_then(|n| n.as_i64().map(|val| val == 100)))
                        })
                    })
                })
            })
        })
        .unwrap_or(false);

    assert!(!hit);
}

#[cfg(all(fuzzing, test))]
mod tests {
    use fuzzcheck::mutators::grammar::grammar_based_ast_mutator;

    #[test]
    fn fuzz() {
        let result = fuzzcheck::fuzz_test(super::run_test) // the test function to fuzz
            .mutator(grammar_based_ast_mutator(super::make_grammar())) // the mutator to generate values of &[SampleStruct<u8, SampleEnum>]
            .serde_serializer() // save the test cases to the file system using serde
            .default_sensor_and_pool() // gather observations using the default sensor (i.e. recording code coverage)
            .arguments_from_cargo_fuzzcheck() // take arguments from the cargo-fuzzcheck command line tool
            .stop_after_first_test_failure(true) // stop the fuzzer as soon as a test failure is found
            .launch();
        assert!(result.found_test_failure);
    }
}
