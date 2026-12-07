//! Ash's throws: B = Vertus, D = Recompense, U = close HP + fire, F = LK then HK. Motions + the opponent's thrown
//! motions are built with the Throw bone from KOF's victim anims; the RELEASE frames below match them. Hits on the held opponent = catch-only ATTACKs; the launch = ATTACK_ABS THROW + ATK_HIT_ABS.
//! The finishing hits carry real hitstop (lag 1.8-2.2) + a camera quake.
use smash::{app::lua_bind::*, lib::lua_const::*, lua2cpp::*, phx::*};
use smash_script::*;
use smashline::*;

use crate::common::*;

/// the launch (ATTACK_ABS THROW) + the usual catch attack, set on frame 1
unsafe fn launch(agent: &mut L2CAgentBase, dmg: f32, ang: u64, kbg: i32, bkb: i32) {
    if macros::is_excute(agent) {
        macros::ATTACK_ABS(agent, *FIGHTER_ATTACK_ABSOLUTE_KIND_THROW, 0, dmg, ang, kbg, 0, bkb, 0.0, 1.0,
                           *ATTACK_LR_CHECK_F, 0.0, true, Hash40::new("collision_attr_normal"),
                           *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_THROW);
        macros::ATTACK_ABS(agent, *FIGHTER_ATTACK_ABSOLUTE_KIND_CATCH, 0, 3.0, 361, 100, 0, 60, 0.0, 1.0,
                           *ATTACK_LR_CHECK_F, 0.0, true, Hash40::new("collision_attr_normal"),
                           *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_NONE, *ATTACK_REGION_THROW);
    }
}

/// a hit on the held opponent only (on the Throw bone = where they hang), cleared 2 frames later
unsafe fn held_hit(agent: &mut L2CAgentBase, f: f32, h: H) {
    at(agent, f);
    if macros::is_excute(agent) {
        atk(agent, 0, "throw", h, 6.0, 0.0, 0.0, 0.0);
        AttackModule::set_catch_only_all(agent.module_accessor, true, false);
    }
    at(agent, f + 2.0);
    clear(agent);
}

/// the opponent is let go (launched)
unsafe fn release(agent: &mut L2CAgentBase, f: f32) {
    at(agent, f);
    if macros::is_excute(agent) {
        let boma = agent.module_accessor;
        let o = WorkModule::get_int64(boma, *FIGHTER_STATUS_THROW_WORK_INT_TARGET_OBJECT);
        let g = WorkModule::get_int64(boma, *FIGHTER_STATUS_THROW_WORK_INT_TARGET_HIT_GROUP);
        let n = WorkModule::get_int64(boma, *FIGHTER_STATUS_THROW_WORK_INT_TARGET_HIT_NO);
        macros::ATK_HIT_ABS(agent, *FIGHTER_ATTACK_ABSOLUTE_KIND_THROW, Hash40::new("throw"), o, g, n);
        AttackModule::clear_all(boma);
    }
}

/// slope + per hit (frame, big): rumble, and the camera quake on the big ones
unsafe fn throw_expr(agent: &mut L2CAgentBase, hits: &[(f32, bool)]) {
    if macros::is_excute(agent) {
        macros::FT_ATTACK_ABS_CAMERA_QUAKE(agent, *FIGHTER_ATTACK_ABSOLUTE_KIND_THROW, *CAMERA_QUAKE_KIND_NONE);
        slope!(agent, *MA_MSC_CMD_SLOPE_SLOPE, *SLOPE_STATUS_LR);
    }
    for &(f, big) in hits {
        at(agent, f);
        if macros::is_excute(agent) {
            macros::RUMBLE_HIT(agent, Hash40::new(if big { "rbkind_attackl" } else { "rbkind_attackm" }), 0);
            if big {
                macros::QUAKE(agent, *CAMERA_QUAKE_KIND_M);
            }
        }
    }
}

/// a finishing hit: heavier hitstop
fn heavy(h: H, lag: f32) -> H {
    H { lag, ..h }
}

/// the flash where the opponent is let go
unsafe fn fx_release(agent: &mut L2CAgentBase, f: f32) {
    at(agent, f);
    if macros::is_excute(agent) {
        macros::EFFECT(agent, Hash40::new("sys_smash_flash_s"), Hash40::new("throw"), 0, 0, 0, 0, 0, 0, 1.5, 0, 0, 0,
                       0, 0, 0, true);
    }
}

// ---------------------------------------------------------------- forward: close LK (f8) then far HK: hit f27,
// launch f28 = the kick fully out (KOF 5DF 11-12)
unsafe extern "C" fn game_throwf(agent: &mut L2CAgentBase) {
    launch(agent, 5.0, 40, 75, 60);
    held_hit(agent, 8.0, kick(2.0, 361, 100, 0, 30, *ATTACK_SOUND_LEVEL_S));
    held_hit(agent, 27.0, heavy(kick(3.0, 40, 100, 0, 30, *ATTACK_SOUND_LEVEL_L), 1.8));
    release(agent, 28.0);
}
unsafe extern "C" fn effect_throwf(agent: &mut L2CAgentBase) {
    trail(agent, 6.0, "legr", 4, false);
    fx_impact(agent, 8.0, 5.0, 8.0, 0.6);
    trail_off(agent, 12.0);
    trail(agent, 22.0, "legr", 5, false);
    fx_impact(agent, 27.0, 16.0, 10.0, 0.9);
    fx_release(agent, 28.0);
    trail_off(agent, 30.0);
}
unsafe extern "C" fn sound_throwf(agent: &mut L2CAgentBase) {
    se(agent, 2.0, "se_common_throw_02");
    se(agent, 6.0, "se_dolly_swing_s");
    se(agent, 23.0, "se_dolly_swing_l");
    se(agent, 24.0, "vc_dolly_attack06");         // his heavy shout on the HK
}
unsafe extern "C" fn expression_throwf(agent: &mut L2CAgentBase) { throw_expr(agent, &[(8.0, false), (27.0, true)]); }

// ---------------------------------------------------------------- back: Vertus - he swings them round behind him,
// spinning kick back into them, launched on the contact (f42). Like TERRY's own game_throwb (dumped
// ACMD: REVERSE_LR at f29, ATK_HIT_ABS at f30) the facing is reversed the frame before the release. REVERSE_LR flips
// only the LOGICAL facing - the model keeps its orientation for the rest of the status, which is why the motion itself
// turns him and ends in his MIRRORED stand; the game shows the new facing once the status ends. Without it he
// ends still facing his old way with the opponent behind -> Terry's slot auto-turns him (his turn motion); turning
// the MOTION as well is wrong.
// The launch angle is relative to the NEW facing: 45 = up and away from where he started.
unsafe extern "C" fn game_throwb(agent: &mut L2CAgentBase) {
    launch(agent, 11.0, 45, 70, 70);
    at(agent, 41.0);
    if macros::is_excute(agent) {
        macros::REVERSE_LR(agent);
    }
    release(agent, 42.0);
}
unsafe extern "C" fn effect_throwb(agent: &mut L2CAgentBase) {
    dust(agent, 12.0, 2.0);
    trail(agent, 35.0, "legl", 7, false);
    fx_impact(agent, 42.0, 14.0, 10.0, 1.1);     // in front of his NEW facing (reversed at f41)
    fx_release(agent, 42.0);
    trail_off(agent, 44.0);
    dust(agent, 48.0, 0.0);
}
unsafe extern "C" fn sound_throwb(agent: &mut L2CAgentBase) {
    se(agent, 2.0, "se_common_throw_02");
    se(agent, 3.0, "vc_dolly_special_sb02");      // his KOF Vertus throw voice
    se(agent, 14.0, "se_dolly_swing_s");
    se(agent, 37.0, "se_dolly_swing_l");
}
unsafe extern "C" fn expression_throwb(agent: &mut L2CAgentBase) { throw_expr(agent, &[(42.0, true)]); }

// ---------------------------------------------------------------- up: close HP (the rising palm) + green fire (f7)
unsafe extern "C" fn game_throwhi(agent: &mut L2CAgentBase) {
    launch(agent, 5.0, 90, 90, 70);
    held_hit(agent, 6.0, punch(3.0, 90, 100, 0, 30, *ATTACK_SOUND_LEVEL_M));    
    release(agent, 7.0);
}
unsafe extern "C" fn effect_throwhi(agent: &mut L2CAgentBase) {
    fire_on(agent, 3.0, "handl", 0.0, 0.0, 0.5);
    trail(agent, 4.0, "arml", 5, false);
    fx_arc(agent, 5.0, (3.0, 15.0, 2.0), (-34.5, 0.4, 105.0), 0.67, 1.5);
    fx_impact(agent, 6.0, 15.0, 7.0, 0.8);
    fire_drop(agent, 7.0, "throw", 0.0, 1.3, 1.0);
    fx_release(agent, 7.0);
    trail_off(agent, 11.0);
}
unsafe extern "C" fn sound_throwhi(agent: &mut L2CAgentBase) {
    se(agent, 2.0, "se_common_throw_02");
    se(agent, 3.0, "vc_dolly_attack04");          // medium grunt on the palm
    se(agent, 4.0, "se_dolly_swing_m");
}
unsafe extern "C" fn expression_throwhi(agent: &mut L2CAgentBase) { throw_expr(agent, &[(6.0, false)]); }

// ---------------------------------------------------------------- down: Recompense - his hand at their face, he
// turns away, then the FLICK of his hand (KOF 38-40) sets off the EXPLOSION in their face (f25) that launches them
// (f26)
unsafe extern "C" fn game_throwlw(agent: &mut L2CAgentBase) {
    launch(agent, 4.0, 80, 75, 65);
    held_hit(agent, 25.0, H { snd: *COLLISION_SOUND_ATTR_FIRE,
                              ..heavy(punch(5.0, 80, 100, 0, 30, *ATTACK_SOUND_LEVEL_L), 2.2) });
    release(agent, 26.0);
}
unsafe extern "C" fn effect_throwlw(agent: &mut L2CAgentBase) {
    fire_on(agent, 3.0, "handl", 0.0, 0.0, 0.4);
    fire_drop(agent, 24.0, "handl", 0.0, 0.6, 1.4);
    fire_drop(agent, 25.0, "throw", 4.0, 1.5, 1.2);
    fx_impact(agent, 25.0, 12.0, 8.0, 1.2);
    fx_release(agent, 26.0);
}
unsafe extern "C" fn sound_throwlw(agent: &mut L2CAgentBase) {
    se(agent, 2.0, "se_common_throw_02");
    se(agent, 3.0, "vc_dolly_special_sb01");      // his KOF Recompense throw voice
    se(agent, 4.0, "se_dolly_swing_m");
    se(agent, 23.0, "se_dolly_swing_s");
}
unsafe extern "C" fn expression_throwlw(agent: &mut L2CAgentBase) { throw_expr(agent, &[(25.0, true)]); }

pub fn install(agent: &mut Agent) {
    install_acmd(agent, "throwf", game_throwf, effect_throwf, sound_throwf, expression_throwf);
    install_acmd(agent, "throwb", game_throwb, effect_throwb, sound_throwb, expression_throwb);
    install_acmd(agent, "throwhi", game_throwhi, effect_throwhi, sound_throwhi, expression_throwhi);
    install_acmd(agent, "throwlw", game_throwlw, effect_throwlw, sound_throwlw, expression_throwlw);
}
