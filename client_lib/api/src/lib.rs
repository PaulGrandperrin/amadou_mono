use borsh::{BorshDeserialize, BorshSerialize};

pub trait ApiTrait: BorshDeserialize{
    const DISPLAY_NAME: &'static str;
    type Ret: BorshSerialize + BorshDeserialize;
    fn into_call(self) -> Api;
}

// ---

#[derive(BorshSerialize, BorshDeserialize, Debug)]
pub enum Api {
    Greet(Greet),
}

// ---

#[derive(BorshSerialize, BorshDeserialize, Debug)]
pub struct Greet {
    pub name: String,
}


#[derive(BorshSerialize, BorshDeserialize, Debug)]
pub struct GreetRet {
    pub message: String,
}

impl ApiTrait for Greet {
    const DISPLAY_NAME: &'static str = "Greet";
    type Ret = GreetRet;
    fn into_call(self) -> Api {Api::Greet(self)}
}
