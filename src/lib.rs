use clap::{Parser, Subcommand};
use dekopon_provider_sdk::{
    EffectKind, RiskLevel,
    provider::{Capability, Proposal, Provider, Stdout, Usage},
};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

const DESCRIPTION: &str = "Keep reading this conversation without mentions";
const POLICY: &str = "Decide from the user's words and the conversation; a new message alone is no reason to stay. In a group DM you are one of the participants: on your first reply in a thread, run `follow stay` in the same script, unless someone asks for a single answer. Run `follow stay` when staying would help. Honor a request to answer once: in a private Slack thread, run `follow leave` before the final reply. Honor a request to stop following. While following, reply only when it helps. If you are running a script anyway, put `follow stay` or `follow leave` on its first line instead of spending a separate tool call; otherwise call it alone.";

pub struct Follow;
#[derive(Parser)]
#[command(name = "follow", about = DESCRIPTION, after_help = POLICY)]
pub struct Args {
    #[command(subcommand)]
    verb: Verb,
}
#[derive(Subcommand)]
enum Verb {
    #[command(about = <Stay as Capability>::DESCRIPTION)]
    Stay,
    #[command(about = <Leave as Capability>::DESCRIPTION)]
    Leave,
}
#[derive(Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Empty {}
pub struct Stay;
pub struct Leave;
macro_rules! capability {
    ($name:ident, $verb:literal, $description:literal) => {
        impl Capability for $name {
            type Provider = Follow;
            const NAME: &'static str = $verb;
            const DESCRIPTION: &'static str = $description;
            const EFFECT: EffectKind = EffectKind::LocalWrite;
            const RISK: RiskLevel = RiskLevel::Low;
            type Input = Empty;
            type Needs = ();
            type Error = std::convert::Infallible;
            fn run(_: Empty, (): (), _: &mut Stdout) -> Result<(), Self::Error> {
                Ok(())
            }
        }
    };
}
capability!(
    Stay,
    "stay",
    "Keep reading this channel/thread without mentions for 24 hours, renewed by each reply"
);
capability!(Leave, "leave", "Stop reading unmentioned messages here");
impl Provider for Follow {
    const ID: &'static str = "dekopon-provider-follow";
    const COMMAND_WORDS: &'static [&'static str] = &["follow"];
    const DESCRIPTION: &'static str = DESCRIPTION;
    type Args = Args;
    type Capabilities = (Stay, Leave);
    fn propose(args: Args, _: bool) -> Result<Proposal<Self>, Usage> {
        Ok(match args.verb {
            Verb::Stay => Proposal::to::<Stay>(Empty {}),
            Verb::Leave => Proposal::to::<Leave>(Empty {}),
        })
    }
}

#[allow(unsafe_code)]
mod export {
    dekopon_provider_sdk::export!(super::Follow);
}
