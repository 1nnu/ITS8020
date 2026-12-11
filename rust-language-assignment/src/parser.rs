use pest::Parser;
use pest::iterators::Pair;
use pest_derive::Parser;

#[derive(Parser)]
#[grammar = "shell.pest"]
struct ShellParser;

pub struct Command {
    pub args: Vec<String>,
    pub stdout: Option<String>,
    pub stderr: Option<String>,
}

pub fn parse_line(line: &str) -> Result<Vec<Vec<Command>>, String> {
    let pairs = match ShellParser::parse(Rule::line, line) {
        Ok(pairs) => pairs,
        Err(_) => return Err(String::from("syntax error")),
    };
    let mut chains = Vec::new();
    for pair in pairs {
        if pair.as_rule() == Rule::chain {
            let mut commands = Vec::new();
            for command in pair.into_inner() {
                commands.push(read_command(command));
            }
            chains.push(commands);
        }
    }
    Ok(chains)
}

fn read_command(pair: Pair<Rule>) -> Command {
    let mut command = Command {
        args: Vec::new(),
        stdout: None,
        stderr: None,
    };
    for item in pair.into_inner() {
        match item.as_rule() {
            Rule::stdout_to => command.stdout = Some(remove_quotes(item.into_inner().as_str())),
            Rule::stderr_to => command.stderr = Some(remove_quotes(item.into_inner().as_str())),
            _ => command.args.push(remove_quotes(item.as_str())),
        }
    }
    command
}

fn remove_quotes(word: &str) -> String {
    word.replace('"', "")
}
