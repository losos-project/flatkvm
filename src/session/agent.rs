//! Listens to the guest's agent and passes what it says on to the event loop.

use std::sync::mpsc::Sender;

use flatkvm::message;
use flatkvm_qemu::agent::{AgentHost, AgentMessage};
use log::debug;

pub struct AgentListener {
    agent: AgentHost,
    sender: Sender<message::Message>,
}

impl AgentListener {
    pub fn new(agent: AgentHost, sender: Sender<message::Message>) -> AgentListener {
        AgentListener { agent, sender }
    }

    pub fn get_and_process_event(&mut self) -> bool {
        match self.agent.get_event().expect("Error listening for events") {
            AgentMessage::AgentAppExitCode(ec) => {
                debug!("Application exited on VM");
                self.sender
                    .send(message::Message::AppExit(ec.code))
                    .unwrap();
            }
            AgentMessage::ClipboardEvent(ce) => {
                debug!("VM sent a clipboard event");
                self.sender
                    .send(message::Message::RemoteClipboardEvent(ce))
                    .unwrap();
            }
            AgentMessage::DbusNotification(dn) => {
                debug!("VM sent a dbus notification");
                self.sender
                    .send(message::Message::RemoteDbusNotification(dn))
                    .unwrap();
            }
            AgentMessage::AgentClosed => {
                debug!("Connection to agent closed");
                self.sender.send(message::Message::AgentClosed).unwrap();
                return false;
            }
            _ => panic!("unexpected event"),
        }
        true
    }
}
