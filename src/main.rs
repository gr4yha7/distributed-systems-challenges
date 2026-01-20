use std::io::{StdoutLock, Write};

use anyhow::{Context, bail};
use serde::{Serialize, Deserialize};

#[derive(Debug, Serialize, Deserialize)]
struct Message {
    src: String,
    dest: String,
    body: Body,
}

#[derive(Debug, Serialize, Deserialize)]
struct Body {
    msg_id: Option<usize>,
    in_reply_to: Option<usize>,
    #[serde(flatten)]
    payload: Payload,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "type")]
#[serde(rename_all = "snake_case")]
enum Payload {
    Echo { echo: String },
    EchoOk { echo: String },
    Init { node_id: String, node_ids: Vec<String> },
    InitOk,
}

struct EchoNode {
    id: String,
    msg_id: usize,
}
impl EchoNode {
    fn new(id: String, msg_id: usize) -> Self {
        Self { id, msg_id }
    }
}

impl EchoNode {
    fn handle(&mut self, input: Message, output: &mut StdoutLock) -> anyhow::Result<()> {
        match input.body.payload {
            Payload::Echo { echo } => {
                let reply = Message {
                    src: input.dest,
                    dest: input.src,
                    body: Body {
                        msg_id: Some(self.msg_id),
                        in_reply_to: input.body.msg_id,
                        payload: Payload::EchoOk { echo },
                    },
                };
                serde_json::to_writer(&mut *output, &reply)?;
                output.write_all(b"\n")?;
                self.msg_id += 1;
            },
            Payload::EchoOk { .. } => {},
            Payload::Init { node_id, .. } => {
                let reply = Message {
                    src: input.dest,
                    dest: input.src,
                    body: Body {
                        msg_id: None,
                        in_reply_to: input.body.msg_id,
                        payload: Payload::InitOk,
                    },
                };
                serde_json::to_writer(&mut *output, &reply)?;
                output.write_all(b"\n")?;
                self.id = node_id;
            },
            Payload::InitOk => bail!("Maelstrom node received init_ok message (not allowed)"),
        }
        Ok(())
    }
}

fn main() -> anyhow::Result<()> {
    let stdin = std::io::stdin().lock();
    let mut stdout = std::io::stdout().lock();
    // let mut output = serde_json::Serializer::new(stdout);

    let mut node = EchoNode::new(String::new(), 1);

    let inputs = serde_json::Deserializer::from_reader(stdin).into_iter();
    for input in inputs {
        let input = input.context("Maelstrom input from STDIN could not be deserialized")?;
        node.handle(input, &mut stdout).context("Error handling message")?;
    }

    Ok(())
}