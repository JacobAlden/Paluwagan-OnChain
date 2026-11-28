#![no_std]
use soroban_sdk::{
    contract, contractimpl, contracttype, token, Address, Env, Vec,
};

#[contracttype]
#[derive(Clone)]
pub enum DataKey {
    Config,   // circle settings
    Members,  // list of members, in payout order
    Round,    // current round (0-based) = index of who gets paid
    Paid,     // members who paid in the current round
}

#[contracttype]
#[derive(Clone)]
pub struct Config {
    pub organizer: Address,
    pub token: Address,   // token used for contributions (XLM on testnet)
    pub amount: i128,     // contribution per member per round (in stroops)
    pub max_members: u32,
}

#[contracttype]
#[derive(Clone)]
pub struct Status {
    pub round: u32,
    pub max_members: u32,
    pub amount: i128,
    pub members: Vec<Address>,
    pub paid: Vec<Address>,
    pub completed: bool,
}

#[contract]
pub struct PaluwaganContract;

#[contractimpl]
impl PaluwaganContract {
    /// Organizer sets up the circle. Can only be done once.
    pub fn create(env: Env, organizer: Address, token: Address, amount: i128, max_members: u32) {
        organizer.require_auth();
        if env.storage().instance().has(&DataKey::Config) {
            panic!("circle already created");
        }
        if amount <= 0 || max_members < 2 {
            panic!("invalid amount or member count");
        }
        let config = Config { organizer, token, amount, max_members };
        env.storage().instance().set(&DataKey::Config, &config);
        env.storage().instance().set(&DataKey::Members, &Vec::<Address>::new(&env));
        env.storage().instance().set(&DataKey::Paid, &Vec::<Address>::new(&env));
        env.storage().instance().set(&DataKey::Round, &0u32);
    }

    /// A member joins. Payout order = join order.
    pub fn join(env: Env, member: Address) {
        member.require_auth();
        let config = Self::config(&env);
        let mut members: Vec<Address> = env.storage().instance().get(&DataKey::Members).unwrap();
        if members.len() >= config.max_members {
            panic!("circle is full");
        }
        if members.contains(&member) {
            panic!("already joined");
        }
        members.push_back(member);
        env.storage().instance().set(&DataKey::Members, &members);
    }

    /// A member pays their contribution for the current round.
    pub fn contribute(env: Env, member: Address) {
        member.require_auth();
        let config = Self::config(&env);
        let members: Vec<Address> = env.storage().instance().get(&DataKey::Members).unwrap();
        let round: u32 = env.storage().instance().get(&DataKey::Round).unwrap();
        let mut paid: Vec<Address> = env.storage().instance().get(&DataKey::Paid).unwrap();

        if members.len() < config.max_members {
            panic!("circle not full yet");
        }
        if round >= config.max_members {
            panic!("circle completed");
        }
        if !members.contains(&member) {
            panic!("not a member");
        }
        if paid.contains(&member) {
            panic!("already paid this round");
        }

        let client = token::Client::new(&env, &config.token);
        client.transfer(&member, &env.current_contract_address(), &config.amount);

        paid.push_back(member);
        env.storage().instance().set(&DataKey::Paid, &paid);
    }

    /// When everyone has paid, send the pot to this round's recipient.
    /// Anyone can call it.
    pub fn payout(env: Env) {
        let config = Self::config(&env);
        let members: Vec<Address> = env.storage().instance().get(&DataKey::Members).unwrap();
        let round: u32 = env.storage().instance().get(&DataKey::Round).unwrap();
        let paid: Vec<Address> = env.storage().instance().get(&DataKey::Paid).unwrap();

        if round >= config.max_members {
            panic!("circle completed");
        }
        if paid.len() < config.max_members {
            panic!("not everyone has paid yet");
        }

        let recipient = members.get(round).unwrap();
        let pot = config.amount * (config.max_members as i128);
        let client = token::Client::new(&env, &config.token);
        client.transfer(&env.current_contract_address(), &recipient, &pot);

        env.storage().instance().set(&DataKey::Round, &(round + 1));
        env.storage().instance().set(&DataKey::Paid, &Vec::<Address>::new(&env));
    }

    /// Read the current state of the circle.
    pub fn status(env: Env) -> Status {
        let config = Self::config(&env);
        let round: u32 = env.storage().instance().get(&DataKey::Round).unwrap();
        Status {
            round,
            max_members: config.max_members,
            amount: config.amount,
            members: env.storage().instance().get(&DataKey::Members).unwrap(),
            paid: env.storage().instance().get(&DataKey::Paid).unwrap(),
            completed: round >= config.max_members,
        }
    }

    fn config(env: &Env) -> Config {
        env.storage().instance().get(&DataKey::Config).expect("circle not created")
    }
}