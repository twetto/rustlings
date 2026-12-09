// This is a quiz for the following sections:
// - Strings
// - Vecs
// - Move semantics
// - Modules
// - Enums
//
// Let's build a little machine in the form of a function. As input, we're going
// to give a list of strings and commands. These commands determine what action
// is going to be applied to the string. It can either be:
// - Uppercase the string
// - Trim the string
// - Append "bar" to the string a specified amount of times
//
// The exact form of this will be:
// - The input is going to be a Vector of 2-length tuples,
//   the first element is the string, the second one is the command.
// - The output element is going to be a vector of strings.

enum Command {
    Uppercase,
    Trim,
    Append(usize),
}

// Probably not necessary but it'd be interesting
type Input = Vec<(String, Command)>;

mod my_module {
    use super::Command;
    use super::Input;

    // TODO: Complete the function as described above.
    // pub fn transformer(input: ???) -> ??? { ??? }
    pub fn transformer(input: Input) -> Vec<String> {
        // This is my first version
        // let mut output = Vec::new();
        // for (string, command) in input {
        //     let transformed = match command {
        //         Command::Uppercase => string.to_uppercase(),
        //         Command::Trim => string.trim().to_string(),
        //         Command::Append(n) => string + &"bar".repeat(n),
        //     };
        //     output.push(transformed);
        // }
        // output

        // But since we have Input, try this iter version:
        // collect() sizes the Vec automatically, since map() keeps the length.
        // The for-loop version needs Vec::with_capacity(input.len()) to do the same
        input
            // into_ is here to take ownership
            // otherwise String will cause us trouble
            .into_iter()
            .map(|(string, command)| match command {
                Command::Uppercase => string.to_uppercase(),
                Command::Trim => string.trim().to_string(),
                // If we use iter() without into_ anyway, it should be this instead
                // Command::Append(n) => string.to_owned() + &"bar".repeat(*n),
                Command::Append(n) => string + &"bar".repeat(n),
            })
            .collect()
    }
}

fn main() {
    // You can optionally experiment here.
}

#[cfg(test)]
mod tests {
    // TODO: What do we need to import to have `transformer` in scope?
    // use ???;
    use super::Command;
    use super::my_module::transformer;

    #[test]
    fn it_works() {
        let input = vec![
            ("hello".to_string(), Command::Uppercase),
            (" all roads lead to rome! ".to_string(), Command::Trim),
            ("foo".to_string(), Command::Append(1)),
            ("bar".to_string(), Command::Append(5)),
        ];
        let output = transformer(input);

        assert_eq!(
            output,
            [
                "HELLO",
                "all roads lead to rome!",
                "foobar",
                "barbarbarbarbarbar",
            ]
        );
    }
}
