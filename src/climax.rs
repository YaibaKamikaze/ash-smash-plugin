//! FINAL SMASH = his KOF XV Climax "Espoir" on TERRY'S OWN Final Smash: the first hit sends the opponent into a
//! cutscene that plays the rest of the climax. No status code, no per-frame code, no grab / throw: Terry's statuses
//! (FINAL -> FINAL_READY -> FINAL_SCENE01-05 -> FINAL_END) and his scene / end game scripts run as they are - they
//! catch the opponent with his Power Geyser article, hold them through the cutscene, hit them in it and launch them
//! at the end. Ash brings his animation (KOF's ESPWAR_00 start, ESPWAR_01 cut into Terry's five scene lengths, with
//! their THROW bone - where Terry's statuses hold the opponent - keyed on KOF's own victim side of the climax), KOF's
//! cameras (d04finalstart + d04visualscene01-05, which Terry's statuses request), and here:
//! - the START game script = Terry's, retimed to KOF: the start camera from f1 at KOF speed (no speed-ups), his
//!   Triple Geyser (the catch, then the two ABS hits, in his rhythm) as Ash's hand sweeps the flame wave out;
//! - the START effects: only Ash's own green fire on his hand until the geysers rise, then only the geysers;
//! - in the cutscene TERRY'S OWN Final Smash / Power Wave / Buster Wolf effects in Ash's flame colour (dimmed),
//!   timed to KOF's climax (the hand auras, the vortex arcs, the ground blasts; the geysers carry on through the hit
//!   into the cutscene) and Ash's green fire bursting on the opponent from the vortex lift to the launch. Their
//!   screen lines (the Final Smash background, fills, the cutscene backdrop on / off) are kept exactly - only his
//!   fighters' light turned down (CHAR_LIGHT);
//! - KOF's own climax sounds + his voice lines at KOF's moments (his own se bank);
//! - Terry's geysers (dolly_burst) = his own Power Geyser effects in Ash's flame colour, Ash's costumes only.
use smash::{app::lua_bind::*, lib::{lua_const::*, L2CValue}, lua2cpp::*, phx::Hash40};
use smash_script::*;
use smashline::{Priority::*, *};

use crate::common::*;

/// his hand sweeps low and the flame wave leaves it (KOF f100)
const WAVE_F0: f32 = 100.0;
/// Terry's Triple Geyser: three geysers one after another at his own spots (the article places them), the first as
/// Ash's hand sweeps the wave out, the next two (his ABS hits) in TERRY'S rhythm - his f40 / 60 / 90 with the motion
/// at 1.5x from f40 = 13 and 33 frames after the first. Only the article's geysers, one at a time like his:
/// FINAL_READY has no effects of Ash's (Terry's has none)
const BURST_CATCH: f32 = 104.0;
const ABS_HIT: f32 = BURST_CATCH + 13.0;
const ABS_FINAL3: f32 = BURST_CATCH + 33.0;
/// Terry's fighters' fill in his Final Smash = colour (1, 0.95, 0.9), light 1.2: Ash came out washed out and pink in
/// it -> a softer fill that keeps his normal look
const CHAR_FILL: (f32, f32, f32) = (0.8, 0.76, 0.72);
const CHAR_LIGHT: f32 = 0.8;
/// Terry's effects (geysers, auras, arcs) at this much of Ash's flame colour: dimmer than his own flames
const FX_DIM: f32 = 0.75;

/// Ash's flame colour, dimmed for Terry's effects
unsafe fn fx_tint(boma: Boma) -> (f32, f32, f32) {
    let c = flame(boma).1;
    (c.0 * FX_DIM, c.1 * FX_DIM, c.2 * FX_DIM)
}

/// green fire bursting on the opponent (the Throw bone holds them in the cutscene) every `step` frames over f0..=f1 -
/// from the vortex lift on, never at the start of the cutscene
unsafe fn burn_opponent(agent: &mut L2CAgentBase, f0: f32, f1: f32, step: f32, size: f32, rate: f32) {
    let mut f = f0;
    while f <= f1 {
        fire_drop(agent, f, "throw", 0.0, size, rate);
        f += step;
    }
}

/// a Final Smash scene sound (the cutscene camera is far from him: no 3D falloff)
unsafe fn se_scene(agent: &mut L2CAgentBase, f: f32, name: &str) {
    at(agent, f);
    if macros::is_excute(agent) {
        macros::PLAY_SE_NO_3D(agent, Hash40::new(name));
    }
}

/// where the opponent is in the cutscene (= KOF's victim, as keyed on the Throw bone): (scene frame, x, y, z) keys
const VORTEX: [(f32, f32, f32, f32); 7] = [(0.0, -11.0, 8.0, 33.0), (8.0, -12.0, 18.0, 33.0), (16.0, -12.0, 49.0, 34.0),
                                           (24.0, -12.0, 65.0, 33.0), (32.0, -13.0, 71.0, 33.0),
                                           (40.0, -14.0, 74.0, 34.0), (48.0, -14.0, 75.0, 35.0)];
const TOP: (f32, f32, f32) = (-14.0, 75.0, 35.0);
const LANDED: (f32, f32, f32) = (0.0, 2.0, 27.0);

fn vortex_at(f: f32) -> (f32, f32, f32) {
    let i = VORTEX.iter().rposition(|k| k.0 <= f).unwrap_or(0).min(VORTEX.len() - 2);
    let (a, b) = (VORTEX[i], VORTEX[i + 1]);
    let u = ((f - a.0) / (b.0 - a.0)).clamp(0.0, 1.0);
    (a.1 + (b.1 - a.1) * u, a.2 + (b.2 - a.2) * u, a.3 + (b.3 - a.3) * u)
}

/// one of Terry's own effects in Ash's flame colour, left at (x = depth, y, z = in front) from him, rotated
unsafe fn tfx_at(agent: &mut L2CAgentBase, f: f32, name: &str, (x, y, z): (f32, f32, f32), rot: (f32, f32, f32),
                 size: f32, rate: f32) {
    at(agent, f);
    if macros::is_excute(agent) {
        let c = fx_tint(agent.module_accessor);
        macros::EFFECT(agent, Hash40::new(name), Hash40::new("top"), x, y, z, rot.0, rot.1, rot.2, size, 0, 0, 0, 0, 0,
                       0, true);
        macros::LAST_EFFECT_SET_COLOR(agent, c.0, c.1, c.2);
        if rate != 1.0 {
            macros::LAST_EFFECT_SET_RATE(agent, rate);
        }
    }
}

/// one of Terry's own effects in Ash's flame colour, following a bone
unsafe fn tfx_on(agent: &mut L2CAgentBase, f: f32, name: &str, bone: &str, size: f32) {
    at(agent, f);
    if macros::is_excute(agent) {
        let c = fx_tint(agent.module_accessor);
        macros::EFFECT_FOLLOW(agent, Hash40::new(name), Hash40::new(bone), 0, 0, 0, 0, 0, 0, size, true);
        macros::LAST_EFFECT_SET_COLOR(agent, c.0, c.1, c.2);
    }
}

unsafe fn tfx_off(agent: &mut L2CAgentBase, f: f32, name: &str) {
    at(agent, f);
    if macros::is_excute(agent) {
        macros::EFFECT_OFF_KIND(agent, Hash40::new(name), false, true);
    }
}

/// the swirl: Terry's wave arc (his Power Wave swing) whirling round (x, y, z) - KOF's vortex ribbons
unsafe fn swirl(agent: &mut L2CAgentBase, f: f32, (x, y, z): (f32, f32, f32), k: i32, size: f32) {
    let yaw = k as f32 * 72.0;
    let pitch = if k % 2 == 0 { 70.0 } else { -60.0 };
    tfx_at(agent, f, "dolly_wave_arc", (x, y, z), (pitch, yaw, -45.0), size, 1.0);
}

// ================================================================ the start (status FINAL)
/// Terry's game_finalstart / finalairstart (identical), retimed to KOF's start
unsafe extern "C" fn game_finalstart(agent: &mut L2CAgentBase) {
    let boma = agent.module_accessor;
    if macros::is_excute(agent) {
        agent.clear_lua_stack();
        agent.push_lua_stack(&mut L2CValue::new_bool(true));
        smash::app::sv_animcmd::FT_SET_FINAL_SMASH_LIGHT(agent.lua_state_agent);
        agent.clear_lua_stack();
        macros::CHECK_VALID_FINAL_START_CAMERA(agent, 0, 7, 20, 0, 0, 0);
        macros::SLOW_OPPONENT(agent, 15.0, BURST_CATCH);
    }
    if !WorkModule::is_flag(boma, *FIGHTER_INSTANCE_WORK_ID_FLAG_DISABLE_FINAL_START_CAMERA) {
        at(agent, 1.0);
        if macros::is_excute(agent) {
            macros::FT_SET_FINAL_FEAR_FACE(agent, 40);
            macros::REQ_FINAL_START_CAMERA(agent, Hash40::new("d04finalstart.nuanmb"), true);
            macros::FT_START_CUTIN(agent);
        }
    } else if macros::is_excute(agent) {
        let scale = PostureModule::scale(boma);
        macros::CAM_ZOOM_IN_arg5(agent, 5.0, 0.0, scale * 2.1, 0.0, 0.0);
        macros::FT_START_CUTIN(agent);
    }
    at(agent, BURST_CATCH - 1.0);
    if macros::is_excute(agent) {
        macros::CAM_ZOOM_OUT(agent);
    }
    at(agent, BURST_CATCH);
    if macros::is_excute(agent) {
        camera!(agent, *MA_MSC_CMD_CAMERA_CAM_RESET);
        camera!(agent, *MA_MSC_CMD_CAMERA_CAM_RECT, 45, 0, 0, 0);
        ArticleModule::generate_article(boma, *FIGHTER_DOLLY_GENERATE_ARTICLE_BURST, false, -1);
    }
    at(agent, ABS_HIT);
    if macros::is_excute(agent) {
        macros::ATTACK_ABS(agent, *FIGHTER_DOLLY_ATTACK_ABSOLUTE_KIND_FINAL, 0, 6.0, 361, 80, 1, 0, 0.5, 1.0,
                           *ATTACK_LR_CHECK_POS, 0.0, true, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_M,
                           *COLLISION_SOUND_ATTR_FIRE, *ATTACK_REGION_NONE);
        AttackModule::set_no_dead_all(boma, true, true);
        WorkModule::on_flag(boma, *FIGHTER_DOLLY_STATUS_FINAL_WORK_FLAG_ABS_HIT);
        ArticleModule::generate_article(boma, *FIGHTER_DOLLY_GENERATE_ARTICLE_BURST, false, -1);
    }
    at(agent, ABS_FINAL3);
    if macros::is_excute(agent) {
        macros::ATTACK_ABS(agent, *FIGHTER_DOLLY_ATTACK_ABSOLUTE_KIND_FINAL, 0, 12.0, 361, 80, 1, 0, 0.3, 1.0,
                           *ATTACK_LR_CHECK_POS, 0.0, true, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_M,
                           *COLLISION_SOUND_ATTR_FIRE, *ATTACK_REGION_NONE);
        AttackModule::set_no_dead_all(boma, true, true);
        WorkModule::on_flag(boma, *FIGHTER_DOLLY_STATUS_FINAL_WORK_FLAG_ATTACK_ABS_FINAL3);
        WorkModule::on_flag(boma, *FIGHTER_DOLLY_STATUS_FINAL_WORK_FLAG_ABS_HIT);
        ArticleModule::generate_article(boma, *FIGHTER_DOLLY_GENERATE_ARTICLE_BURST, false, -1);
    }
    at(agent, ABS_FINAL3 + 15.0);
    if macros::is_excute(agent) {
        macros::CAM_ZOOM_OUT(agent);
    }
}

/// Terry's Final Smash screen (background + fill kept as his, his fighters' light turned down). Before the geysers only
/// Ash's own green fire, the geysers the only effects once they're launched: the flame crackling round his left hand
/// through KOF's close-up and on his fingertips, put out as the first geyser rises
unsafe extern "C" fn effect_finalstart(agent: &mut L2CAgentBase) {
    if macros::is_excute(agent) {
        EffectModule::req_screen(agent.module_accessor, Hash40::new("bg_dolly_final"), false, false, false);
        macros::FILL_SCREEN_MODEL_COLOR(agent, 0, 0, CHAR_FILL.0, CHAR_FILL.1, CHAR_FILL.2, 0, 0, 0, 1, CHAR_LIGHT,
                                        *smash::lib::lua_const::EffectScreenLayer::CHAR, *EFFECT_SCREEN_PRIO_FINAL);
    }
    fire_on(agent, 20.0, "handl", 0.0, 0.0, 0.7);
    fire_on(agent, 30.0, "handl", 0.0, 0.0, 0.5);
    at(agent, BURST_CATCH);
    if macros::is_excute(agent) {
        macros::EFFECT_OFF_KIND(agent, flame(agent.module_accessor).0, false, true);
    }
}

/// KOF's climax sounds (Ash's own se bank, in Terry's final01-05 tracks) and voice lines (final01-04) at KOF's
/// moments: his line f8, the
/// fingertip flame f63, the wave as it leaves his hand (KOF f122, 15 f before its hit - Ash's catch comes sooner),
/// the burn and his second line with the geysers (KOF: just after the hit)
unsafe extern "C" fn sound_finalstart(agent: &mut L2CAgentBase) {
    se(agent, 8.0, "vc_dolly_final01");
    se(agent, 63.0, "se_dolly_final01");
    se(agent, WAVE_F0, "se_dolly_final02");
    se(agent, BURST_CATCH + 6.0, "se_dolly_final03");
    se(agent, ABS_HIT + 16.0, "vc_dolly_final02");
}

// ================================================================ the cutscene (Terry's FINAL_SCENE01-05)
// timed to KOF's ESPWAR_01 (scene 1 = its f150, 2 = 184, 3 = 245, 4 = 296, 5 = 350): the hand
// ignites ~KOF 196 (scene 2 f12), the vortex runs 245-339, the fingertip flame in his closing pose ~387 (scene 5 f37)
/// the back of his head, turning (Terry's scene 1 takes the backdrop of the freeze down); his hand starts to glow
unsafe extern "C" fn effect_visualscene01(agent: &mut L2CAgentBase) {
    if macros::is_excute(agent) {
        macros::EFFECT_OFF_KIND(agent, Hash40::new("sys_bg_black"), true, true);
        macros::EFFECT_OFF_KIND(agent, Hash40::new("sys_bg_vortex"), true, true);
        EffectModule::remove_screen(agent.module_accessor, Hash40::new("bg_effect_test1"), -1);
    }
    tfx_on(agent, 20.0, "dolly_fainal_aura", "handl", 1.0);
}

/// the flame column on his raised hand (KOF ESPWAR_01 157)
unsafe extern "C" fn sound_visualscene01(agent: &mut L2CAgentBase) {
    se_scene(agent, 7.0, "se_dolly_final04");
}

/// he raises his hand and it ignites (KOF ~196 = f12: Terry's Buster Wolf hand aura + a flame). No dolly_fainal_hit1
/// on the scene's hit: it is a screen-sized slash backdrop made for Terry's camera - in front of KOF's it fills the
/// screen with green planes and black bars; the hit shows on the opponent anyway
unsafe extern "C" fn effect_visualscene02(agent: &mut L2CAgentBase) {
    tfx_off(agent, 1.0, "dolly_fainal_aura");
    tfx_on(agent, 10.0, "dolly_fainal_buster_aura", "handl", 1.0);
    fire_on(agent, 12.0, "handl", 0.0, 0.0, 0.8);
}

/// the vortex: a geyser column under the opponent, Terry's opponent aura on them and his wave arcs whirling round
/// them as it lifts them (KOF: ~70 units up), Ash's green fire bursting on them once they're lifted
unsafe extern "C" fn effect_visualscene03(agent: &mut L2CAgentBase) {
    tfx_off(agent, 1.0, "dolly_fainal_buster_aura");
    let (x, z) = (VORTEX[0].1, VORTEX[0].3);
    tfx_at(agent, 2.0, "dolly_volcano_base", (x, 0.0, z), (0.0, 0.0, 0.0), 1.2, 0.6);
    tfx_at(agent, 2.0, "dolly_volcano", (x, 0.0, z), (0.0, 0.0, 0.0), 1.2, 0.6);
    tfx_on(agent, 3.0, "dolly_fainal_aura2", "throw", 1.0);
    let mut f = 4.0;
    let mut k = 0;
    while f < 50.0 {
        swirl(agent, f, vortex_at(f), k, 1.3);
        if f >= 12.0 {                                          // once the aura has lifted them: green fire on them
            fire_drop(agent, f, "throw", 0.0, 1.4, 1.3);
        }
        f += 4.0;
        k += 1;
    }
}

/// the vortex (KOF 249, 4.2 s: on into the blast) and his third line (KOF 263)
unsafe extern "C" fn sound_visualscene03(agent: &mut L2CAgentBase) {
    se_scene(agent, 4.0, "se_dolly_final05");
    se_scene(agent, 18.0, "vc_dolly_final03");
}

/// the top of the vortex: his hand burns (Terry's scene 4 hand aura), the arcs whirl on round them up there and the
/// green fire keeps bursting on them
unsafe extern "C" fn effect_visualscene04(agent: &mut L2CAgentBase) {
    tfx_on(agent, 1.0, "dolly_fainal_buster_aura", "handl", 1.0);
    let mut f = 2.0;
    let mut k = 0;
    while f < 50.0 {
        swirl(agent, f, TOP, k, 1.4);
        fire_drop(agent, f, "throw", 0.0, 1.4, 1.3);
        f += 5.0;
        k += 1;
    }
    burn_opponent(agent, 52.0, 57.0, 5.0, 1.4, 1.3);
}

/// the opponent bursting into green flame on Terry's two scene hits (f6 / f22) and burning as they fall, the flame on
/// his finger in his closing pose (KOF ~387 = f37), Terry's ground blast + a last burst where they land (f96, their
/// fall slowed). No Terry scene 5 backdrop (dolly_fainal_bg2) and no dolly_fainal_hit1 slashes: both are placed for
/// Terry's camera - in KOF's the backdrop's edge shows as a black wedge and its streaks cross in front of Ash; the
/// scene keeps the cutscene sky of scenes 3-4
unsafe extern "C" fn effect_visualscene05(agent: &mut L2CAgentBase) {
    tfx_off(agent, 1.0, "dolly_fainal_buster_aura");
    tfx_off(agent, 1.0, "dolly_fainal_aura2");
    for f in [6.0, 22.0] {                                      // Terry's scene hits: the opponent bursts into flame
        fire_drop(agent, f, "throw", 0.0, 2.6, 1.0);
        fire_drop(agent, f + 1.0, "throw", 6.0, 1.8, 1.2);
    }
    burn_opponent(agent, 28.0, 34.0, 6.0, 1.0, 1.6);           // burning as they fall
    fire_on(agent, 37.0, "handl", 0.0, 0.0, 0.6);
    burn_opponent(agent, 40.0, 94.0, 6.0, 1.0, 1.6);
    fire_drop(agent, 96.0, "throw", 0.0, 2.2, 1.0);
    tfx_at(agent, 96.0, "dolly_fainal_buster_ground", LANDED, (0.0, 0.0, 0.0), 1.0, 0.7);
}

/// his last line (KOF 358)
unsafe extern "C" fn sound_visualscene05(agent: &mut L2CAgentBase) {
    se_scene(agent, 9.0, "vc_dolly_final04");
}

// ================================================================ the end (Terry's FINAL_END: the launch)
/// Terry's screen lines (the cutscene backdrop off, the fill and its fade) + his Buster Wolf ground blast under the
/// launch (where the opponent lies), the opponent going up in green flame
unsafe extern "C" fn effect_finalend(agent: &mut L2CAgentBase) {
    if macros::is_excute(agent) {
        EffectModule::remove_screen(agent.module_accessor, Hash40::new("bg_effect_test1"), -1);
        macros::FILL_SCREEN_MODEL_COLOR(agent, 1, 0, 0.18, 0.16, 0.14, 0, 0, 0, 1, 1.2,
                                        *smash::lib::lua_const::EffectScreenLayer::GROUND, *EFFECT_SCREEN_PRIO_FINAL);
    }
    let (x, _, z) = LANDED;
    tfx_at(agent, 1.0, "dolly_buster_ground", (x, 0.0, z), (0.0, 0.0, 0.0), 1.0, 1.0);
    tfx_at(agent, 1.0, "dolly_buster_ground_blow", (x, 0.0, z), (0.0, 0.0, 0.0), 1.0, 1.0);
    fire_drop(agent, 1.0, "throw", 0.0, 2.4, 1.0);             // the launch: the opponent goes up in flames
    fire_on(agent, 2.0, "handl", 0.0, 0.0, 0.6);
    at(agent, 40.0);
    if macros::is_excute(agent) {
        macros::CANCEL_FILL_SCREEN(agent, 1, 30);
        macros::CANCEL_FILL_SCREEN(agent, 0, 30);
    }
}

/// Terry's own Power Geyser (his script's lines) - for Ash's costumes in his flame colour
unsafe fn burst_fx(agent: &mut L2CAgentBase, size: f32, rate: f32, flash: bool) {
    if !macros::is_excute(agent) {
        return;
    }
    let boma = agent.module_accessor;
    let tint = is_ash_costume(costume(boma)).then(|| fx_tint(boma));
    macros::LANDING_EFFECT(agent, Hash40::new("null"), Hash40::new("top"), -3, 0, 0, 0, 0, 0, 1.5, 0, 0, 0, 0, 0, 0,
                           false);
    let parts: &[&str] = if flash { &["dolly_volcano_ground", "dolly_volcano_base", "dolly_volcano", "dolly_volcano_flash"] }
                         else { &["dolly_volcano_ground", "dolly_volcano_base", "dolly_volcano"] };
    for p in parts {
        macros::EFFECT_FOLLOW(agent, Hash40::new(p), Hash40::new("top"), 0, 0, -3, 0, 0, 0, size, true);
        if rate != 1.0 {
            macros::LAST_EFFECT_SET_RATE(agent, rate);
        }
        if let Some(c) = tint {
            macros::LAST_EFFECT_SET_COLOR(agent, c.0, c.1, c.2);
        }
    }
}

unsafe extern "C" fn effect_burst_final(agent: &mut L2CAgentBase) { burst_fx(agent, 1.0, 1.2, false); }
unsafe extern "C" fn effect_burst_final2(agent: &mut L2CAgentBase) { burst_fx(agent, 0.9, 1.1, true); }
unsafe extern "C" fn effect_burst_final3(agent: &mut L2CAgentBase) { burst_fx(agent, 1.0, 1.0, true); }

pub fn install(agent: &mut Agent) {
    for name in ["finalstart", "finalairstart"] {
        agent
            .acmd(&format!("game_{name}"), game_finalstart, Low)
            .acmd(&format!("effect_{name}"), effect_finalstart, Low)
            .acmd(&format!("sound_{name}"), sound_finalstart, Low);
    }
    // Terry's scene sounds are his own SEs / voice: Ash's replace them (his scene 4 had effects only; scene 2 = the
    // burn going on)
    agent
        .acmd("effect_visualscene01", effect_visualscene01, Low)
        .acmd("sound_visualscene01", sound_visualscene01, Low)
        .acmd("effect_visualscene02", effect_visualscene02, Low)
        .acmd("sound_visualscene02", no_script, Low)
        .acmd("effect_visualscene03", effect_visualscene03, Low)
        .acmd("sound_visualscene03", sound_visualscene03, Low)
        .acmd("effect_visualscene04", effect_visualscene04, Low)
        .acmd("effect_visualscene05", effect_visualscene05, Low)
        .acmd("sound_visualscene05", sound_visualscene05, Low)
        .acmd("effect_finalend", effect_finalend, Low)
        .acmd("effect_finalairend", effect_finalend, Low);
}

/// Terry's geyser article: Ash's colour for Ash's costumes (the script checks the costume as well)
pub fn install_burst() {
    let mut burst = Agent::new("dolly_burst");
    burst.set_costume(ash_costumes());
    burst
        .acmd("effect_final", effect_burst_final, Low)
        .acmd("effect_final2", effect_burst_final2, Low)
        .acmd("effect_final3", effect_burst_final3, Low)
        .install();
}
