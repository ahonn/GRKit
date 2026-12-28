//! The program of the Wireless Transfer module: it sends photos of the card to a
//! device with LocalSend on the network of the person, or to an Apple device with
//! AirDrop. The Wi-Fi service of GRKit
//! starts it after a change of the Wireless Transfer page (`grkit_serve::wireless`), and
//! it ends when the page has all that it asked for.

mod airdrop;
mod card;
mod chip;
mod network;
mod page;
mod send;
mod tls;

use grkit_serve::wireless::Client;
use std::process::ExitCode;

fn main() -> ExitCode {
    let Some(package) = std::env::args_os().nth(1) else {
        return ExitCode::FAILURE;
    };
    let service = page::Service(Client::new(
        std::io::stdin().lock(),
        std::io::stdout().lock(),
    ));
    let card = card::Card {
        root: grkit_core::card::LINUX_CARD.into(),
    };
    let mut sender = page::Wireless {
        card: &card,
        package: package.into(),
        host: &service,
    };
    if page::run(&service, &card, &mut sender) {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}
