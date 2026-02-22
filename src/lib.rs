use std::sync::RwLock;

use zed_extension_api::{
    self as zed, Command, SlashCommand, SlashCommandArgumentCompletion, SlashCommandOutput,
    SlashCommandOutputSection, Worktree,
};

struct HurlExtension {
    root_path: RwLock<Option<String>>,
}

impl zed::Extension for HurlExtension {
    fn new() -> Self
    where
        Self: Sized,
    {
        Self {
            root_path: RwLock::new(None),
        }
    }

    fn complete_slash_command_argument(
        &self,
        command: SlashCommand,
        args: Vec<String>,
    ) -> Result<Vec<SlashCommandArgumentCompletion>, String> {
        match command.name.as_str() {
            "http-send" => {
                println!("http-send args: {:?}", args);
                if let Ok(guard) = self.root_path.read() {
                    if let Some(wt) = guard.clone() {
                        if let Ok(op) = Command::new("lsd").arg(wt).output() {
                            println!("http-send ls:\n{}", String::from_utf8(op.stdout).unwrap());
                        }
                        return Ok(vec![SlashCommandArgumentCompletion {
                            label: "Please call init first 🟢".to_string(),
                            new_text: "ok".to_string(),
                            run_command: false,
                        }]);
                    }
                }

                return Ok(vec![SlashCommandArgumentCompletion {
                    label: "Please call init first 🔴".to_string(),
                    new_text: "err".to_string(),
                    run_command: false,
                }]);
            }
            "http-var" => {
                println!("http-var args {:?}", args);
                Ok(vec![
                    SlashCommandArgumentCompletion {
                        label: "Set variable: key1=value1 key2=value2".to_string(),
                        new_text: "set".to_string(),
                        run_command: false,
                    },
                    SlashCommandArgumentCompletion {
                        label: "Remove variable: key1 key2".to_string(),
                        new_text: "remove".to_string(),
                        run_command: false,
                    },
                    SlashCommandArgumentCompletion {
                        label: "List".to_string(),
                        new_text: "list".to_string(),
                        run_command: false,
                    },
                ])
            }
            command => Err(format!(
                "complete_slash_command_argument unknown slash command: \"{command}\""
            )),
        }
    }

    fn run_slash_command(
        &self,
        command: SlashCommand,
        args: Vec<String>,
        worktree: Option<&Worktree>,
    ) -> Result<SlashCommandOutput, String> {
        match command.name.as_str() {
            "http-init" => {
                if let Some(wt) = worktree {
                    if let Ok(mut guard) = self.root_path.write() {
                        guard.replace(wt.root_path());
                        let text = format!("worktree: {}", wt.root_path());
                        return Ok(SlashCommandOutput {
                            sections: vec![SlashCommandOutputSection {
                                range: (0..text.len()).into(),
                                label: "Init success 🟢".to_string(),
                            }],
                            text,
                        });
                    }
                }

                return Err("Init failure 🔴".to_string());
            }
            "http-send" => {
                let text = format!("Some content {:?}", args);
                Ok(SlashCommandOutput {
                    sections: vec![SlashCommandOutputSection {
                        range: (0..text.len()).into(),
                        label: "Label http-send 🔥".to_string(),
                    }],
                    text,
                })
            }
            "http-var" => {
                let text = format!("Some content {:?}", args);
                Ok(SlashCommandOutput {
                    sections: vec![SlashCommandOutputSection {
                        range: (0..text.len()).into(),
                        label: "Label http-var 🔥".to_string(),
                    }],
                    text,
                })
            }
            command => Err(format!(
                "run_slash_command unknown slash command: \"{command}\""
            )),
        }
    }
}

zed::register_extension!(HurlExtension);
