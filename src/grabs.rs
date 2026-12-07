//! Ash's grab + pummel = GANON's, fitted to Ash's body (grabbing hand on Ganon's path x0.869; the miss / dash /
//! release / pivot endings settle into ASH's stand). Scripts = Ganon's (WuBoytH's dumped ACMD), boxes x0.869
//! (Ash / Ganon size); his own grab sound (se_ganon_*) isn't in Terry's bank -> the common swing; pummel = his knee.
use smash::{app::lua_bind::*, lib::lua_const::*, lua2cpp::*, phx::*};
use smash_script::*;
use smashline::*;

use crate::common::*;

/// rebound on at f-1, the ground box (size, y, z from..to) + the air box at f, cleared 3 f later
unsafe fn grab_boxes(agent: &mut L2CAgentBase, f: f32, g: (f32, f32, f32, f32), a: (f32, f32, f32, f32)) {
    at(agent, f - 1.0);
    if macros::is_excute(agent) {
        GrabModule::set_rebound(agent.module_accessor, true);
    }
    at(agent, f);
    if macros::is_excute(agent) {
        macros::CATCH(agent, 0, Hash40::new("top"), g.0, 0.0, g.1, g.2, Some(0.0), Some(g.1), Some(g.3),
                      *FIGHTER_STATUS_KIND_CAPTURE_PULLED, *COLLISION_SITUATION_MASK_G);
        macros::CATCH(agent, 1, Hash40::new("top"), a.0, 0.0, a.1, a.2, Some(0.0), Some(a.1), Some(a.3),
                      *FIGHTER_STATUS_KIND_CAPTURE_PULLED, *COLLISION_SITUATION_MASK_A);
    }
    macros::game_CaptureCutCommon(agent);
    at(agent, f + 3.0);
    if macros::is_excute(agent) {
        grab!(agent, *MA_MSC_CMD_GRAB_CLEAR_ALL);
        WorkModule::on_flag(agent.module_accessor, *FIGHTER_STATUS_CATCH_FLAG_CATCH_WAIT);
        GrabModule::set_rebound(agent.module_accessor, false);
    }
}

/// the grab's swing sound from f for 10 frames (Ganon's timing)
unsafe fn grab_sound(agent: &mut L2CAgentBase, f: f32) {
    se(agent, f, "se_common_swing_05");
    at(agent, f + 10.0);
    if macros::is_excute(agent) {
        macros::STOP_SE(agent, Hash40::new("se_common_swing_05"));
    }
}

unsafe fn grab_expr(agent: &mut L2CAgentBase, rumble: f32) {
    if macros::is_excute(agent) {
        slope!(agent, *MA_MSC_CMD_SLOPE_SLOPE, *SLOPE_STATUS_LR);
    }
    at(agent, rumble);
    if macros::is_excute(agent) {
        ControlModule::set_rumble(agent.module_accessor, Hash40::new("rbkind_nohits"), 0, false, 0x50000000);
    }
}

unsafe extern "C" fn game_catch(agent: &mut L2CAgentBase) {
    grab_boxes(agent, 8.0, (3.5, 7.8, 3.5, 8.7), (1.7, 7.8, 1.7, 10.4));
}
unsafe extern "C" fn sound_catch(agent: &mut L2CAgentBase) { grab_sound(agent, 4.0); }
unsafe extern "C" fn expression_catch(agent: &mut L2CAgentBase) { grab_expr(agent, 7.0); }

unsafe extern "C" fn game_catchdash(agent: &mut L2CAgentBase) {
    grab_boxes(agent, 11.0, (2.8, 7.8, 3.5, 10.3), (1.4, 7.8, 2.1, 11.6));
}
unsafe extern "C" fn sound_catchdash(agent: &mut L2CAgentBase) { grab_sound(agent, 8.0); }
unsafe extern "C" fn expression_catchdash(agent: &mut L2CAgentBase) { grab_expr(agent, 10.0); }

unsafe extern "C" fn game_catchturn(agent: &mut L2CAgentBase) {
    grab_boxes(agent, 12.0, (3.5, 7.8, -3.5, -13.6), (1.7, 7.8, -1.7, -15.3));
}
unsafe extern "C" fn sound_catchturn(agent: &mut L2CAgentBase) { grab_sound(agent, 4.0); }
unsafe extern "C" fn expression_catchturn(agent: &mut L2CAgentBase) { grab_expr(agent, 11.0); }

/// pummel: Ganon's knee (1.6 dmg, hitlag 2.3, heavy sound)
unsafe extern "C" fn game_catchattack(agent: &mut L2CAgentBase) {
    at(agent, 2.0);
    if macros::is_excute(agent) {
        let h = H { lag: 2.3, snd: *COLLISION_SOUND_ATTR_HEAVY, reg: *ATTACK_REGION_KNEE,
                    ..kick(1.6, 80, 100, 30, 0, *ATTACK_SOUND_LEVEL_S) };
        atk(agent, 0, "top", h, 5.6, 0.0, 8.7, 7.0);
        AttackModule::set_catch_only_all(agent.module_accessor, true, false);
    }
    at(agent, 3.0);
    clear(agent);
}
unsafe extern "C" fn effect_catchattack(agent: &mut L2CAgentBase) {
    at(agent, 1.0);
    if macros::is_excute(agent) {
        macros::FOOT_EFFECT(agent, Hash40::new("sys_run_smoke"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1.3, 0, 0, 0, 0,
                            0, 0, false);
        macros::EFFECT_ALPHA(agent, Hash40::new("sys_attack_impact"), Hash40::new("top"), -1, 11.3, 7.2, 0, 0, 0, 1.3,
                             0, 0, 0, 0, 0, 0, true, 1.5);
        macros::EFFECT_FOLLOW_NO_STOP(agent, Hash40::new("sys_attack_speedline"), Hash40::new("top"), -3.5, 7.8, -1,
                                      -23, 25, 0, 0.87, true);
    }
}
unsafe extern "C" fn expression_catchattack(agent: &mut L2CAgentBase) {
    if macros::is_excute(agent) {
        slope!(agent, *MA_MSC_CMD_SLOPE_SLOPE, *SLOPE_STATUS_LR);
    }
    at(agent, 2.0);
    if macros::is_excute(agent) {
        macros::RUMBLE_HIT(agent, Hash40::new("rbkind_attacks"), 0);
    }
}

pub fn install(agent: &mut Agent) {
    install_acmd(agent, "catch", game_catch, no_script, sound_catch, expression_catch);
    install_acmd(agent, "catchdash", game_catchdash, no_script, sound_catchdash, expression_catchdash);
    install_acmd(agent, "catchturn", game_catchturn, no_script, sound_catchturn, expression_catchturn);
    install_acmd(agent, "catchattack", game_catchattack, effect_catchattack, no_script, expression_catchattack);
}
