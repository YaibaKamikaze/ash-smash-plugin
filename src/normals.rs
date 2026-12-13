//! Ash's normals and aerials: hitboxes / effects / sounds / rumble timed to his own KOF motions.
//!
//! Timing = motion frames, measured on the motions (they all play 1:1). KOF attacks snap a
//! limb out in 1-3 frames and hold the pose, so each window = the snap + part of the hold. Several hitboxes of one
//! swing share ids and are REPLACED in place (sweet -> late), never cleared and re-made: clear_all resets the hit
//! history. End lag = the motion_list cancel frames (the side tilts: 33). Jab = 1-2 (attack_combo_max 2 in
//! config_param.toml); the back tilt and the chained d-tilt are Ash's own kinds (attack_s3_b / attack_lw3_2, chosen
//! in phase2.rs).
use smash::{app::lua_bind::*, lib::lua_const::*, lua2cpp::*};
use smash_script::*;
use smashline::*;

use crate::common::*;

// ================================================================ jab 1-2
/// far LP: the fist rises f1-4 (y 13.7 -> 17) to head height. Boxes from f1 with a big fist while it is low, so
/// short fighters are caught on the way up; a small pull in, fixed knockback = 16 f of hitstun (true combo into the
/// side tilt's f12 kick)
unsafe extern "C" fn game_attack11(agent: &mut L2CAgentBase) {
    // the fist is up and out from f4 (HandL y 17 z 6.3), so the boxes start there; angle 105 = the slight pull in
    let h = punch(2.5, 105, 100, 40, 0, *ATTACK_SOUND_LEVEL_S);
    at(agent, 4.0);
    if macros::is_excute(agent) {
        atk(agent, 0, "handl", h, 6.0, 1.0, 0.0, 0.0);
        atk(agent, 1, "arml", h, 3.8, 1.4, 0.0, 0.0);
        atk(agent, 2, "arml", h, 3.0, -1.0, 0.0, 0.0);
        atk(agent, 3, "top", h, 4.0, 0.0, 8.0, 8.5);     // low, for the small ones (Kirby: the fist passes over)
    }
    special_cancel(agent, 4.0);
    // one set f4-6, no clear in between: a clear resets who was hit, so a second set would hit everyone twice
    at(agent, 7.0);
    clear(agent);
    flag(agent, 8.0, true, *FIGHTER_STATUS_ATTACK_FLAG_ENABLE_COMBO);
    flag(agent, 8.0, true, *FIGHTER_STATUS_ATTACK_FLAG_ENABLE_NO_HIT_COMBO);
}
unsafe extern "C" fn effect_attack11(agent: &mut L2CAgentBase) {
    fx_speedline(agent, 3.0, 16.0, 3.0, 0.0, -10.0, 0.35);
    fx_impact(agent, 4.0, 17.0, 7.5, 0.5);
}
unsafe extern "C" fn sound_attack11(agent: &mut L2CAgentBase) { se(agent, 3.0, "se_dolly_swing_s"); }
unsafe extern "C" fn expression_attack11(agent: &mut L2CAgentBase) { expr(agent, 4.0, false); }

/// the KNEE finisher: knee up f5-6 (y 14-15, z 7.5), foot hanging below. Jab 1's combo flags are still on in this
/// status -> switched off so the jab ends here
unsafe extern "C" fn game_attack12(agent: &mut L2CAgentBase) {
    if macros::is_excute(agent) {
        WorkModule::off_flag(agent.module_accessor, *FIGHTER_STATUS_ATTACK_FLAG_ENABLE_COMBO);
        WorkModule::off_flag(agent.module_accessor, *FIGHTER_STATUS_ATTACK_FLAG_ENABLE_NO_HIT_COMBO);
    }
    at(agent, 5.0);
    if macros::is_excute(agent) {
        let h = H { lag: 1.2, ..kick(6.0, 50, 75, 0, 40, *ATTACK_SOUND_LEVEL_L) };
        atk(agent, 0, "kneer", h, 4.5, 0.0, 0.0, 0.0);
        atk(agent, 1, "legr", h, 3.5, 2.5, 0.0, 0.0);
        atk(agent, 2, "kneer", h, 3.8, 2.5, 0.0, 0.0);
        atk(agent, 3, "kneer", h, 4.0, 5.0, 0.0, 0.0);
    }
    special_cancel(agent, 5.0);
    at(agent, 9.0);
    clear(agent);
}
unsafe extern "C" fn effect_attack12(agent: &mut L2CAgentBase) { fx_impact(agent, 5.0, 14.5, 8.5, 0.6); }
unsafe extern "C" fn sound_attack12(agent: &mut L2CAgentBase) { se(agent, 4.0, "se_dolly_swing_m"); }
unsafe extern "C" fn expression_attack12(agent: &mut L2CAgentBase) { expr(agent, 5.0, true); }

// ================================================================ tilts
/// Floreal (f-tilt and back tilt): the right foot snaps out f12 (y 12, z 12); the hop lands f28. The foot alone (y
/// 8-16) went over small fighters (Kirby) -> a bigger foot + a low box under the kick
unsafe extern "C" fn game_attacks3(agent: &mut L2CAgentBase) {
    at(agent, 12.0);
    if macros::is_excute(agent) {
        let h = kick(9.0, 361, 80, 0, 40, *ATTACK_SOUND_LEVEL_M);
        leg(agent, 0, "r", h, 4.6);
        atk(agent, 2, "top", h, 4.2, 0.0, 6.0, 11.0);
    }
    at(agent, 17.0);
    clear(agent);
}
/// the trail only over the snap: Floreal hops 20 units and a trail keeps world positions (longer = smeared)
unsafe extern "C" fn effect_attacks3(agent: &mut L2CAgentBase) {
    trail(agent, 11.0, "legr", 2, false);
    fx_arc(agent, 11.0, (4.0, 12.0, 2.0), (0.0, 0.0, 180.0), 0.67, 1.2);
    fx_impact(agent, 12.0, 12.0, 12.0, 0.8);
    trail_off(agent, 14.0);
    dust(agent, 28.0, 0.0);
}
unsafe extern "C" fn sound_attacks3(agent: &mut L2CAgentBase) { se(agent, 11.0, "se_dolly_swing_m"); }
unsafe extern "C" fn expression_attacks3(agent: &mut L2CAgentBase) { expr(agent, 12.0, false); }

/// close HP: the left hand rises f4-8 (y 22)
unsafe extern "C" fn game_attackhi3(agent: &mut L2CAgentBase) {
    at(agent, 6.0);
    if macros::is_excute(agent) {
        arm(agent, 0, "l", punch(7.0, 88, 100, 0, 40, *ATTACK_SOUND_LEVEL_M), 4.0);
    }
    at(agent, 11.0);
    clear(agent);
}
unsafe extern "C" fn effect_attackhi3(agent: &mut L2CAgentBase) {
    fx_run_smoke(agent, 4.0, -2.0, 0.8);
    trail(agent, 4.0, "arml", 5, false);
    fx_arc(agent, 5.0, (3.0, 15.0, 2.0), (-34.5, 0.4, 105.0), 0.67, 1.5);
    fx_impact(agent, 7.0, 21.0, 4.0, 0.6);
    trail_off(agent, 11.0);
}
unsafe extern "C" fn sound_attackhi3(agent: &mut L2CAgentBase) { se(agent, 5.0, "se_dolly_swing_m"); }
unsafe extern "C" fn expression_attackhi3(agent: &mut L2CAgentBase) { expr(agent, 6.0, false); }

/// cr.LP: a long low poke along the floor, out on f4, pulls the opponent in a little (angle 170)
const LW3_HIT: f32 = 4.0;
/// the CHAINED d-tilt (attack_lw3_2, phase2.rs) = his crouching LK: the left foot snaps out along the floor f6 (y 1.8,
/// z 9.8), held to f9. Same hit as the poke it replaced (4%, angle 361, special cancel), on the foot
const LW3_2_HIT: f32 = 6.0;
unsafe extern "C" fn game_attacklw3(agent: &mut L2CAgentBase) {
    at(agent, LW3_HIT);
    if macros::is_excute(agent) {
        let h = punch(4.0, 170, 100, 30, 0, *ATTACK_SOUND_LEVEL_S);
        arm(agent, 0, "l", h, 3.0);
        line(agent, 2, h, 2.5, 2.5, 3.0, 2.5, 11.0);
    }
    special_cancel(agent, LW3_HIT);
    at(agent, LW3_HIT + 3.0);
    clear(agent);
}
unsafe extern "C" fn game_attacklw3_2(agent: &mut L2CAgentBase) {
    at(agent, LW3_2_HIT);
    if macros::is_excute(agent) {
        let h = kick(4.0, 361, 100, 30, 0, *ATTACK_SOUND_LEVEL_S);
        leg(agent, 0, "l", h, 3.2);
        line(agent, 2, h, 2.5, 2.0, 3.0, 2.0, 11.0);
    }
    special_cancel(agent, LW3_2_HIT);
    at(agent, LW3_2_HIT + 4.0);
    clear(agent);
}
unsafe extern "C" fn effect_attacklw3(agent: &mut L2CAgentBase) {
    fx_speedline(agent, LW3_HIT, 9.5, 2.0, 0.0, -5.0, 0.4);
    fx_impact(agent, LW3_HIT + 1.0, 10.0, 9.5, 0.6);
}
unsafe extern "C" fn effect_attacklw3_2(agent: &mut L2CAgentBase) {
    trail(agent, LW3_2_HIT - 1.0, "legl", 3, false);
    fx_impact(agent, LW3_2_HIT, 2.0, 11.0, 0.6);
    fx_run_smoke(agent, LW3_2_HIT, 8.0, 0.6);
    trail_off(agent, LW3_2_HIT + 3.0);
}
unsafe extern "C" fn sound_attacklw3(agent: &mut L2CAgentBase) { se(agent, LW3_HIT - 1.0, "se_dolly_swing_s"); }
unsafe extern "C" fn sound_attacklw3_2(agent: &mut L2CAgentBase) { se(agent, LW3_2_HIT - 1.0, "se_dolly_swing_s"); }
unsafe extern "C" fn expression_attacklw3(agent: &mut L2CAgentBase) { expr(agent, LW3_HIT, false); }
unsafe extern "C" fn expression_attacklw3_2(agent: &mut L2CAgentBase) { expr(agent, LW3_2_HIT, false); }

// ================================================================ smash attacks (charge holds = f6 / f5 / f2)
/// far HP: one punch, LEVEL at y 14.7 (f12-16). Fist 6.0 reaches down to y 8.7 so short fighters are hit
unsafe extern "C" fn game_attacks4(agent: &mut L2CAgentBase) {
    flag(agent, 6.0, true, *FIGHTER_STATUS_ATTACK_FLAG_START_SMASH_HOLD);
    at(agent, 11.0);
    if macros::is_excute(agent) {
        let h = punch(15.0, 361, 95, 0, 40, *ATTACK_SOUND_LEVEL_L);
        arm(agent, 0, "l", h, 6.0);
        atk(agent, 2, "top", h, 5.0, 0.0, 8.0, 11.0);    // low, for the small ones (Kirby: the fist passes over)
    }
    at(agent, 16.0);
    clear(agent);
}
unsafe extern "C" fn effect_attacks4(agent: &mut L2CAgentBase) {
    dust(agent, 2.0, 8.0);
    fx_smash_flash(agent, 5.0, 14.0);
    trail(agent, 9.0, "arml", 5, false);
    fx_speedline(agent, 10.0, 15.0, 3.0, 0.0, -10.0, 0.5);
    fire_on(agent, 11.0, "handl", 0.0, 0.0, 0.9);
    fx_impact(agent, 11.0, 15.0, 13.0, 0.7);
    fire_on(agent, 11.0, "top", 15.0, 14.0, 1.0);
    trail_off(agent, 16.0);
}
// smashes + dash attack: his heavy shouts (vc_dolly_attack06 / 07 / attackhard_h01 / attackdash_01)
unsafe extern "C" fn sound_attacks4(agent: &mut L2CAgentBase) {
    se(agent, 9.0, "vc_dolly_attack06");
    se(agent, 7.0, "se_dolly_swing_s");
    se(agent, 10.0, "se_dolly_swing_l");
}
unsafe extern "C" fn expression_attacks4(agent: &mut L2CAgentBase) { expr(agent, 11.0, true); }

/// cr.HP: the left hand f9-11 (y 21)
unsafe extern "C" fn game_attackhi4(agent: &mut L2CAgentBase) {
    flag(agent, 5.0, true, *FIGHTER_STATUS_ATTACK_FLAG_START_SMASH_HOLD);
    at(agent, 9.0);
    if macros::is_excute(agent) {
        arm(agent, 0, "l", punch(15.0, 87, 92, 0, 38, *ATTACK_SOUND_LEVEL_L), 5.0);
    }
    at(agent, 14.0);
    clear(agent);
}
unsafe extern "C" fn effect_attackhi4(agent: &mut L2CAgentBase) {
    fx_smash_flash(agent, 4.0, 10.0);
    trail(agent, 7.0, "arml", 5, false);
    fx_arc(agent, 8.0, (2.0, 16.0, 2.0), (-34.5, 0.4, 105.0), 0.9, 1.3);
    fx_impact(agent, 10.0, 21.0, 5.0, 0.9);
    trail_off(agent, 14.0);
}
unsafe extern "C" fn sound_attackhi4(agent: &mut L2CAgentBase) {
    se(agent, 7.0, "vc_dolly_attack07");
    se(agent, 8.0, "se_dolly_swing_l");
}
unsafe extern "C" fn expression_attackhi4(agent: &mut L2CAgentBase) { expr(agent, 9.0, true); }

/// cr.HK sweep: the right foot f11-13 (y 3, z 10)
unsafe extern "C" fn game_attacklw4(agent: &mut L2CAgentBase) {
    flag(agent, 2.0, true, *FIGHTER_STATUS_ATTACK_FLAG_START_SMASH_HOLD);
    at(agent, 11.0);
    if macros::is_excute(agent) {
        leg(agent, 0, "r", kick(14.0, 30, 90, 0, 35, *ATTACK_SOUND_LEVEL_L), 4.5);
    }
    at(agent, 15.0);
    clear(agent);
}
unsafe extern "C" fn effect_attacklw4(agent: &mut L2CAgentBase) {
    fx_smash_flash(agent, 1.0, 8.0);
    trail(agent, 9.0, "legr", 5, false);
    fx_arc(agent, 10.0, (4.0, 3.0, 2.0), (0.0, 0.0, 180.0), 0.8, 1.3);
    dust(agent, 11.0, 8.0);
    fx_impact(agent, 12.0, 3.0, 11.0, 0.8);
    trail_off(agent, 15.0);
}
unsafe extern "C" fn sound_attacklw4(agent: &mut L2CAgentBase) {
    se(agent, 9.0, "vc_dolly_attackhard_h01");
    se(agent, 10.0, "se_dolly_swing_l");
}
unsafe extern "C" fn expression_attacklw4(agent: &mut L2CAgentBase) { expr(agent, 11.0, true); }

// ================================================================ dash attack (K''s Minute Spike)
/// clean f10-16: left foot + shin + knee (chest height f10-12) and the tucked right leg; late f17-23: the right leg
/// hanging in front + his hips flying into them. Same ids = one hit
unsafe extern "C" fn game_attackdash(agent: &mut L2CAgentBase) {
    at(agent, 10.0);
    if macros::is_excute(agent) {
        let h = kick(10.0, 50, 80, 0, 60, *ATTACK_SOUND_LEVEL_L);
        leg(agent, 0, "l", h, 4.0);
        atk(agent, 2, "kneel", h, 3.5, 0.0, 0.0, 0.0);
        leg(agent, 3, "r", h, 3.5);
    }
    at(agent, 17.0);
    if macros::is_excute(agent) {
        let h = kick(6.0, 70, 70, 0, 50, *ATTACK_SOUND_LEVEL_M);
        leg(agent, 0, "r", h, 4.0);
        atk(agent, 2, "kneer", h, 3.5, 0.0, 0.0, 0.0);
        atk(agent, 3, "hip", h, 5.0, 0.0, 0.0, 0.0);
        AttackModule::clear(agent.module_accessor, 4, false);
    }
    at(agent, 24.0);
    clear(agent);
}
unsafe extern "C" fn effect_attackdash(agent: &mut L2CAgentBase) {
    dust(agent, 8.0, 0.0);
    fx_speedline(agent, 9.0, 14.0, 3.0, -35.0, 0.0, 0.5);
    trail(agent, 10.0, "legl", 5, false);
    fx_impact(agent, 12.0, 17.0, 11.0, 0.7);
    trail_off(agent, 18.0);
    dust(agent, 31.0, 0.0);
}
unsafe extern "C" fn sound_attackdash(agent: &mut L2CAgentBase) {
    se(agent, 8.0, "vc_dolly_attackdash_01");
    se(agent, 10.0, "se_dolly_swing_l");
}
unsafe extern "C" fn expression_attackdash(agent: &mut L2CAgentBase) { expr(agent, 11.0, true); }

// ================================================================ aerials (green trails only, no white streaks)
/// landing lag on from `a`; each aerial switches it off again (auto-cancel) at its end
unsafe fn landing(agent: &mut L2CAgentBase, a: f32) {
    flag(agent, a, true, *FIGHTER_STATUS_ATTACK_AIR_FLAG_ENABLE_LANDING);
}
unsafe fn auto_cancel(agent: &mut L2CAgentBase, f: f32) {
    flag(agent, f, false, *FIGHTER_STATUS_ATTACK_AIR_FLAG_ENABLE_LANDING);
}

/// j.HP: the left hand f4 (y 18, z 8), held to f14. Big fist + forearm, the space in front of his chest (where the
/// punch passes) and in front of his hips (z 5, back edge at his middle: the old box on the hip reached behind him)
unsafe extern "C" fn game_attackairn(agent: &mut L2CAgentBase) {
    landing(agent, 2.0);
    at(agent, 4.0);
    if macros::is_excute(agent) {
        let h = punch(9.0, 361, 100, 0, 30, *ATTACK_SOUND_LEVEL_M);
        arm(agent, 0, "l", h, 5.5);
        atk(agent, 2, "top", h, 5.0, 0.0, 15.0, 7.0);
        atk(agent, 3, "top", h, 4.5, 0.0, 12.0, 5.0);
    }
    at(agent, 12.0);
    clear(agent);
    auto_cancel(agent, 30.0);
}
unsafe extern "C" fn effect_attackairn(agent: &mut L2CAgentBase) {
    trail(agent, 3.0, "arml", 4, true);
    fx_impact(agent, 5.0, 18.0, 9.0, 0.6);
    trail_off(agent, 10.0);
}
unsafe extern "C" fn sound_attackairn(agent: &mut L2CAgentBase) { se(agent, 3.0, "se_dolly_swing_m"); }
unsafe extern "C" fn expression_attackairn(agent: &mut L2CAgentBase) { expr(agent, 4.0, false); }

/// j.LK: the left foot f4 (y 13, z 12), held to f15
unsafe extern "C" fn game_attackairf(agent: &mut L2CAgentBase) {
    landing(agent, 2.0);
    let h = kick(10.0, 50, 105, 0, 40, *ATTACK_SOUND_LEVEL_M);
    at(agent, 4.0);
    if macros::is_excute(agent) {
        leg(agent, 0, "l", h, 4.5);
        // out of the d-air chain the opponent can be right under / against him (d-air from on top): a low box in
        // front of his hips for the first frames (the chain missed without it)
        if crate::phase2::from_dair(agent.module_accessor) {
            atk(agent, 2, "top", h, 6.0, 0.0, 5.0, 4.5);
        }
    }
    at(agent, 7.0);
    if macros::is_excute(agent) {
        AttackModule::clear(agent.module_accessor, 2, false);
    }
    at(agent, 11.0);
    clear(agent);
    auto_cancel(agent, 32.0);
}
unsafe extern "C" fn effect_attackairf(agent: &mut L2CAgentBase) {
    trail(agent, 3.0, "legl", 4, true);
    fx_impact(agent, 5.0, 13.0, 12.0, 0.7);
    trail_off(agent, 10.0);
}
unsafe extern "C" fn sound_attackairf(agent: &mut L2CAgentBase) { se(agent, 3.0, "se_dolly_swing_m"); }
unsafe extern "C" fn expression_attackairf(agent: &mut L2CAgentBase) { expr(agent, 4.0, false); }

/// backflip kick: both feet whip behind and down f16-18 = SPIKE (feet) / sour (shins), checked BACKWARD; the late
/// part replaces them in place
unsafe extern "C" fn game_attackairb(agent: &mut L2CAgentBase) {
    landing(agent, 2.0);
    let back = |h: H| H { lr: *ATTACK_LR_CHECK_B, ..h };
    at(agent, 15.0);
    if macros::is_excute(agent) {
        let sweet = back(kick(18.0, 270, 80, 0, 30, *ATTACK_SOUND_LEVEL_L));
        let sour = back(kick(13.0, 361, 90, 0, 30, *ATTACK_SOUND_LEVEL_M));
        atk(agent, 0, "kneel", sweet, 4.5, 5.3, 0.0, 0.0);
        atk(agent, 1, "kneer", sweet, 4.5, 5.3, 0.0, 0.0);
        atk(agent, 2, "kneel", sour, 3.5, 2.0, 0.0, 0.0);
        atk(agent, 3, "kneer", sour, 3.5, 2.0, 0.0, 0.0);
    }
    at(agent, 19.0);
    if macros::is_excute(agent) {
        let late = back(kick(10.0, 361, 80, 0, 25, *ATTACK_SOUND_LEVEL_M));
        atk(agent, 0, "kneel", late, 3.5, 5.3, 0.0, 0.0);
        atk(agent, 1, "kneer", late, 3.5, 5.3, 0.0, 0.0);
        atk(agent, 2, "kneel", late, 3.0, 2.0, 0.0, 0.0);
        atk(agent, 3, "kneer", late, 3.0, 2.0, 0.0, 0.0);
    }
    at(agent, 22.0);
    clear(agent);
    auto_cancel(agent, 32.0);
}
unsafe extern "C" fn effect_attackairb(agent: &mut L2CAgentBase) {
    trail(agent, 14.0, "legl", 5, true);
    fx_impact(agent, 16.0, 9.0, -11.0, 0.8);
    trail_off(agent, 20.0);
}
unsafe extern "C" fn sound_attackairb(agent: &mut L2CAgentBase) {
    se(agent, 8.0, "se_dolly_swing_m");
    se(agent, 15.0, "se_dolly_swing_l");
}
unsafe extern "C" fn expression_attackairb(agent: &mut L2CAgentBase) { expr(agent, 16.0, true); }

/// j.HK, overhead axe kick (measured, motion frames): the foot rises over his head (f2-7, y 20-22), sweeps forward f7-8,
/// comes DOWN in front f9-10 (y 14 -> 7, z 10) and rests there. More active frames and bigger boxes than the kick
/// alone, a spike that is reachable but not too easy:
/// - f5-7 a box over his head (hits whoever is above him while the leg rises), the leg boxes from f6 (foot 5.0);
/// - SWEET SPOT = the foot tip coming down, f9-10 (was one frame, 3.2): a spike (straight up out of the d-air chain);
///   the shin and the late foot stay sour;
/// - the late foot lingers to f12.
/// Plays at full speed (the spike is hard enough to land as it is).
unsafe extern "C" fn game_attackairhi(agent: &mut L2CAgentBase) {
    landing(agent, 2.0);
    let rise = kick(10.0, 80, 100, 0, 35, *ATTACK_SOUND_LEVEL_M);
    let sour = kick(8.0, 70, 90, 0, 30, *ATTACK_SOUND_LEVEL_M);
    at(agent, 5.0);
    if macros::is_excute(agent) {
        atk(agent, 2, "top", rise, 5.5, 0.0, 20.0, 0.5);
    }
    at(agent, 6.0);
    if macros::is_excute(agent) {
        leg(agent, 0, "l", rise, 5.0);
    }
    at(agent, 8.0);
    if macros::is_excute(agent) {
        AttackModule::clear(agent.module_accessor, 2, false);
    }
    at(agent, 9.0);
    if macros::is_excute(agent) {
        // the foot = a spike, but straight up out of the d-air chain (the chain never spikes: it sends up)
        let sweet = if crate::phase2::from_dair(agent.module_accessor) { kick(10.0, 85, 70, 0, 45, *ATTACK_SOUND_LEVEL_L) }
                    else { kick(10.0, 275, 75, 0, 25, *ATTACK_SOUND_LEVEL_L) };
        atk(agent, 0, "kneel", sweet, 3.8, 5.6, 0.0, 0.0);
        atk(agent, 1, "kneel", sour, 4.0, 2.5, 0.0, 0.0);
    }
    at(agent, 11.0);
    if macros::is_excute(agent) {
        atk(agent, 0, "kneel", sour, 4.0, 5.3, 0.0, 0.0);
    }
    at(agent, 13.0);
    clear(agent);
    auto_cancel(agent, 34.0);
}
unsafe extern "C" fn effect_attackairhi(agent: &mut L2CAgentBase) {
    trail(agent, 5.0, "legl", 6, true);
    fx_impact(agent, 9.0, 12.0, 10.0, 0.7);
    trail_off(agent, 12.0);
}
unsafe extern "C" fn sound_attackairhi(agent: &mut L2CAgentBase) { se(agent, 5.0, "se_dolly_swing_l"); }
unsafe extern "C" fn expression_attackairhi(agent: &mut L2CAgentBase) { expr(agent, 6.0, true); }

/// d-air's upward boost on hit (gravity-energy speed: ~16 units up, matching the opponent's launch)
const DAIR_RISE: f32 = 1.8;

/// j.LP: ONE hit that takes both up - the opponent launched straight up with set knockback, Ash boosted up on the
/// hit; then it cancels into f-air / a special (phase2.rs)
unsafe extern "C" fn game_attackairlw(agent: &mut L2CAgentBase) {
    landing(agent, 2.0);
    at(agent, 5.0);                 // the fist lands at f4 (hand 17.5 -> 9 in one frame): out from f5
    if macros::is_excute(agent) {
        // set knockback, tilted forward (88 -> 80): from on top the popped opponent still ends in FRONT of him, where
        // the chained f-air / u-air reach
        let h = H { sw: true, ..punch(6.0, 80, 100, 75, 0, *ATTACK_SOUND_LEVEL_M) };
        atk(agent, 0, "handl", h, 5.5, 1.0, 0.0, 0.0);
        atk(agent, 1, "arml", h, 4.5, 1.4, 0.0, 0.0);
        atk(agent, 2, "top", h, 5.0, 0.0, 7.5, 6.5);       // under / in front of him, where the fist lands
    }
    let mut boosted = false;
    for f in 6..=13 {
        at(agent, f as f32);
        if macros::is_excute(agent) {
            if f == 11 {
                AttackModule::clear_all(agent.module_accessor);
            }
            if !boosted && AttackModule::is_infliction_status(agent.module_accessor, *COLLISION_KIND_MASK_HIT) {
                boosted = true;
                sv_kinetic_energy!(set_speed, agent, FIGHTER_KINETIC_ENERGY_ID_GRAVITY, DAIR_RISE);
            }
        }
    }
    auto_cancel(agent, 30.0);
}
unsafe extern "C" fn effect_attackairlw(agent: &mut L2CAgentBase) {
    trail(agent, 3.0, "arml", 4, true);
    fx_impact(agent, 5.0, 9.0, 7.5, 0.6);
    trail_off(agent, 9.0);
}
unsafe extern "C" fn sound_attackairlw(agent: &mut L2CAgentBase) { se(agent, 3.0, "se_dolly_swing_m"); }
unsafe extern "C" fn expression_attackairlw(agent: &mut L2CAgentBase) { expr(agent, 5.0, false); }

pub fn install(agent: &mut Agent) {
    for (name, game, effect, sound, expression) in [
        ("attack11", game_attack11 as AcmdFunction, effect_attack11 as AcmdFunction, sound_attack11 as AcmdFunction,
         expression_attack11 as AcmdFunction),
        ("attack12", game_attack12, effect_attack12, sound_attack12, expression_attack12),
        // Terry's jab 3: his jab is a 1-2 (attack_combo_max 2 in config_param.toml; without lib_paramconfig the
        // game could still reach it - phase2 drops out of it, and it has no hitbox, effect or sound)
        ("attack13", no_script, no_script, no_script, no_script),
        ("attacks3", game_attacks3, effect_attacks3, sound_attacks3, expression_attacks3),
        ("attacks3b", game_attacks3, effect_attacks3, sound_attacks3, expression_attacks3),
        ("attackhi3", game_attackhi3, effect_attackhi3, sound_attackhi3, expression_attackhi3),
        ("attacklw3", game_attacklw3, effect_attacklw3, sound_attacklw3, expression_attacklw3),
        ("attacklw3_2", game_attacklw3_2, effect_attacklw3_2, sound_attacklw3_2, expression_attacklw3_2),
        ("attacks4", game_attacks4, effect_attacks4, sound_attacks4, expression_attacks4),
        ("attackhi4", game_attackhi4, effect_attackhi4, sound_attackhi4, expression_attackhi4),
        ("attacklw4", game_attacklw4, effect_attacklw4, sound_attacklw4, expression_attacklw4),
        ("attackdash", game_attackdash, effect_attackdash, sound_attackdash, expression_attackdash),
        ("attackairn", game_attackairn, effect_attackairn, sound_attackairn, expression_attackairn),
        ("attackairf", game_attackairf, effect_attackairf, sound_attackairf, expression_attackairf),
        ("attackairb", game_attackairb, effect_attackairb, sound_attackairb, expression_attackairb),
        ("attackairhi", game_attackairhi, effect_attackairhi, sound_attackairhi, expression_attackairhi),
        ("attackairlw", game_attackairlw, effect_attackairlw, sound_attackairlw, expression_attackairlw),
    ] {
        install_acmd(agent, name, game, effect, sound, expression);
    }
}
