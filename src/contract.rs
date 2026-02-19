//! Cosmwasm_Stable_Swap_20
//! A 1 Execute smart contract for cosmwasm-stable-swap-20
//! Generated for Dharma256

use cosmwasm_std::{Deps, DepsMut, Env, MessageInfo, Response, StdResult};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, JsonSchema)]
pub struct InstantiateMsg {
    pub owner: String,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ExecuteMsg {
    Execute { value: u64 },
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, JsonSchema)]
pub struct State {
    pub owner: String,
    pub count: u64,
}

pub fn instantiate(
    deps: DepsMut,
    _env: Env,
    _info: MessageInfo,
    msg: InstantiateMsg,
) -> StdResult<Response> {
    Ok(Response::default())
}

pub fn execute(
    deps: DepsMut,
    env: Env,
    info: MessageInfo,
    msg: ExecuteMsg,
) -> StdResult<Response> {
    match msg {
        ExecuteMsg::Execute { value } => execute_execute(deps, env, info, value),
    }
}

fn execute_execute(
    deps: DepsMut,
    env: Env,
    info: MessageInfo,
    value: u64,
) -> StdResult<Response> {
    Ok(Response::new()
        .add_attribute("action", "execute")
        .add_attribute("value", value.to_string()))
}
