//! Shared helpers: per-player state, status boilerplate, script timing, hitboxes, effects and trails.
use smash::{app::{lua_bind::*, sv_animcmd::*, GroundCliffCheckKind, SituationKind}, lib::{lua_const::*, L2CValue},
            lua2cpp::*, phx::*};
use smash_script::*;
use smashline::{Priority::*, *};

pub type Boma = *mut smash::app::BattleObjectModuleAccessor;
pub type StatusFn = unsafe extern "C" fn(&mut L2CFighterCommon) -> L2CValue;

/// per-player state arrays are indexed by entry id
pub const ENTRIES: usize = 8;
/// Ash = dolly's added costumes c56-c63
pub const COSTUME_FIRST: i32 = 56;
pub const COSTUMES: i32 = 8;

pub fn is_ash_costume(c: i32) -> bool {
    (COSTUME_FIRST..COSTUME_FIRST + COSTUMES).contains(&c)
}

/// stick past this sideways = a side / back input (aerials, tilts, specials turned round)
pub const STICK_X: f32 = 0.35;
/// stick past this up / down = an up / down aerial
pub const STICK_Y: f32 = 0.5;

pub fn ash_costumes() -> Vec<usize> {
    (COSTUME_FIRST..COSTUME_FIRST + COSTUMES).map(|c| c as usize).collect()
}

/// fire tint: almost no red / blue, so every flame colour turns green (no orange showing through)
const GREEN: (f32, f32, f32) = (0.05, 1.0, 0.12);
/// the cream (c59) and black / yellow (c63) costumes have BLACK flames: the darkness burn (sys_damage_purple, whose
/// fire2_bk layer is black fire) with its coloured layers dimmed - additive fire (sys_damage_fire) can't be tinted black
const DARK_SLOTS: [i32; 2] = [59, 63];
const DARK: (f32, f32, f32) = (0.2, 0.2, 0.2);

/// the costume slot of this fighter (or of this projectile's owner)
pub unsafe fn costume(boma: Boma) -> i32 {
    let f = if smash::app::utility::get_category(&mut *boma) == *BATTLE_OBJECT_CATEGORY_WEAPON { owner_of(boma) }
            else { boma };
    WorkModule::get_int(f, *FIGHTER_INSTANCE_WORK_ID_INT_COLOR)
}

pub unsafe fn is_dark(boma: Boma) -> bool {
    DARK_SLOTS.contains(&costume(boma))
}

/// the fire effect + tint for this fighter (or this projectile's owner)
pub unsafe fn flame(boma: Boma) -> (Hash40, (f32, f32, f32)) {
    if is_dark(boma) {
        (Hash40::new("sys_damage_purple"), DARK)
    } else {
        (Hash40::new("sys_damage_fire"), GREEN)
    }
}

pub unsafe fn owner_of(w: Boma) -> Boma {
    let id = WorkModule::get_int(w, *WEAPON_INSTANCE_WORK_ID_INT_LINK_OWNER) as u32;
    smash::app::sv_battle_object::module_accessor(id)
}

pub unsafe fn entry(boma: Boma) -> usize {
    WorkModule::get_int(boma, *FIGHTER_INSTANCE_WORK_ID_INT_ENTRY_ID) as usize % ENTRIES
}

pub unsafe fn in_air(boma: Boma) -> bool {
    StatusModule::situation_kind(boma) == *SITUATION_KIND_AIR
}

/// stick (x relative to his facing, y)
pub unsafe fn stick(boma: Boma) -> (f32, f32) {
    (ControlModule::get_stick_x(boma) * PostureModule::lr(boma), ControlModule::get_stick_y(boma))
}

pub unsafe fn special_held(boma: Boma) -> bool {
    ControlModule::check_button_on(boma, *CONTROL_PAD_BUTTON_SPECIAL)
}

/// the motion energy travels the way he faces (it keeps the facing it started with otherwise)
pub unsafe fn set_motion_dir(boma: Boma) {
    let energy = KineticModule::get_energy(boma, *FIGHTER_KINETIC_ENERGY_ID_MOTION)
        as *mut smash::app::FighterKineticEnergyMotion;
    FighterKineticEnergyMotion::set_chara_dir(energy, PostureModule::lr(boma));
}

pub unsafe fn turn_around(boma: Boma) {
    PostureModule::reverse_lr(boma);
    PostureModule::update_rot_y_lr(boma);
}

/// face this way (+1 / -1)
pub unsafe fn face(boma: Boma, lr: f32) {
    if PostureModule::lr(boma) != lr {
        turn_around(boma);
    }
}

/// on the ground or holding a ledge: the once-per-airtime moves come back
pub unsafe fn air_refreshed(boma: Boma) -> bool {
    let st = StatusModule::status_kind(boma);
    !in_air(boma) || st == *FIGHTER_STATUS_KIND_CLIFF_CATCH || st == *FIGHTER_STATUS_KIND_CLIFF_WAIT
}

/// his normal air speed limits (after a move that changed them)
pub unsafe fn restore_air_limits(fighter: &mut L2CFighterCommon) {
    let boma = fighter.module_accessor;
    let xs = WorkModule::get_param_float(boma, smash::hash40("air_speed_x_stable"), 0);
    let ys = WorkModule::get_param_float(boma, smash::hash40("air_speed_y_stable"), 0);
    sv_kinetic_energy!(set_limit_speed, fighter, FIGHTER_KINETIC_ENERGY_ID_CONTROL, xs, 0.0);
    sv_kinetic_energy!(set_limit_speed, fighter, FIGHTER_KINETIC_ENERGY_ID_GRAVITY, ys);
}

/// his double jump is still there
pub unsafe fn jumps_left(boma: Boma) -> bool {
    WorkModule::get_int(boma, *FIGHTER_INSTANCE_WORK_ID_INT_JUMP_COUNT)
        < WorkModule::get_int(boma, *FIGHTER_INSTANCE_WORK_ID_INT_JUMP_COUNT_MAX)
}

/// for a status that must not run (a refused special, a GO super): stand / fall again on the NEXT frame. Leaving in
/// the same frame lets the new status re-read the same press and come straight back - an endless loop that crashes
/// the game.
pub unsafe fn leave_next_frame(fighter: &mut L2CFighterCommon) -> L2CValue {
    fighter.sub_shift_status_main(L2CValue::Ptr(leave_loop as *const () as _))
}

unsafe extern "C" fn leave_loop(fighter: &mut L2CFighterCommon) -> L2CValue {
    let next = if in_air(fighter.module_accessor) { FIGHTER_STATUS_KIND_FALL } else { FIGHTER_STATUS_KIND_WAIT };
    fighter.change_status(next.into(), false.into());
    1.into()
}

/// the end of one of his own ground moves, like Terry's: what is pressed (dash, walk, jump, attack, shield, roll,
/// special ...) starts from here with his CURRENT facing, through the idle's own input check; only with nothing
/// pressed does he go to the idle. (Going straight to WAIT let its Pre auto-turn him first - TURN_AUTO reverses his
/// facing - so a direction held / buffered in the end lag was read against the new facing: after a side-B past the
/// opponent he dashed back toward them instead of running on.)
pub unsafe fn end_on_ground(fighter: &mut L2CFighterCommon) {
    let boma = fighter.module_accessor;
    for group in [*FIGHTER_STATUS_TRANSITION_GROUP_CHK_GROUND_SPECIAL, *FIGHTER_STATUS_TRANSITION_GROUP_CHK_GROUND_ITEM,
                  *FIGHTER_STATUS_TRANSITION_GROUP_CHK_GROUND_CATCH, *FIGHTER_STATUS_TRANSITION_GROUP_CHK_GROUND_ATTACK,
                  *FIGHTER_STATUS_TRANSITION_GROUP_CHK_GROUND_ESCAPE, *FIGHTER_STATUS_TRANSITION_GROUP_CHK_GROUND_GUARD,
                  *FIGHTER_STATUS_TRANSITION_GROUP_CHK_GROUND_JUMP, *FIGHTER_STATUS_TRANSITION_GROUP_CHK_GROUND] {
        WorkModule::enable_transition_term_group(boma, group);
    }
    if !fighter.sub_wait_ground_check_common(false.into()).get_bool() {
        fighter.change_status(FIGHTER_STATUS_KIND_WAIT.into(), false.into());
    }
}

/// a special started with the stick held back turns him round first
pub unsafe fn turn_if_back(boma: Boma) {
    if stick(boma).0 < -STICK_X {
        turn_around(boma);
    }
}

/// shared Pre line of his own statuses (the specials)
pub unsafe fn own_pre(fighter: &mut L2CFighterCommon, log_kind: i32, power_up: i32) -> L2CValue {
    let boma = fighter.module_accessor;
    StatusModule::init_settings(boma, SituationKind(*SITUATION_KIND_NONE), *FIGHTER_KINETIC_TYPE_UNIQ,
                                *GROUND_CORRECT_KIND_KEEP as u32, GroundCliffCheckKind(*GROUND_CLIFF_CHECK_KIND_NONE),
                                true, *FIGHTER_STATUS_WORK_KEEP_FLAG_NONE_FLAG, *FIGHTER_STATUS_WORK_KEEP_FLAG_NONE_INT,
                                *FIGHTER_STATUS_WORK_KEEP_FLAG_NONE_FLOAT, 0);
    FighterStatusModuleImpl::set_fighter_status_data(
        boma, false, *FIGHTER_TREADED_KIND_NO_REAC, false, false, false,
        (log_kind | *FIGHTER_LOG_MASK_FLAG_ACTION_CATEGORY_ATTACK | *FIGHTER_LOG_MASK_FLAG_ACTION_TRIGGER_ON) as u64,
        0, power_up as u32, 0);
    0.into()
}

pub unsafe extern "C" fn status_none(_fighter: &mut L2CFighterCommon) -> L2CValue {
    0.into()
}

/// replace every line of these statuses (Terry's code never runs for them)
pub fn install_status(agent: &mut Agent, kinds: &[i32], pre: StatusFn, main: StatusFn, end: StatusFn) {
    for &k in kinds {
        agent
            .status(Pre, k, pre)
            .status(Init, k, status_none)
            .status(Main, k, main)
            .status(Exec, k, status_none)
            .status(End, k, end)
            .status(Exit, k, status_none);
    }
}

/// a projectile status line with nothing to do
pub unsafe extern "C" fn weapon_none(_weapon: &mut L2CWeaponCommon) -> L2CValue {
    0.into()
}

pub unsafe extern "C" fn no_script(_agent: &mut L2CAgentBase) {}

/// game / effect / sound / expression scripts of one motion
pub fn install_acmd(agent: &mut Agent, name: &str, game: AcmdFunction, effect: AcmdFunction, sound: AcmdFunction,
                    expression: AcmdFunction) {
    agent
        .acmd(&format!("game_{name}"), game, Low)
        .acmd(&format!("effect_{name}"), effect, Low)
        .acmd(&format!("sound_{name}"), sound, Low)
        .acmd(&format!("expression_{name}"), expression, Low);
}

/// the aerial an input means: aerial commands first, else an attack press read with the stick
pub unsafe fn aerial_input(boma: Boma, cat: i32) -> Option<i32> {
    for (f, k) in [(*FIGHTER_PAD_CMD_CAT1_FLAG_ATTACK_AIR_HI, *FIGHTER_COMMAND_ATTACK_AIR_KIND_HI),
                   (*FIGHTER_PAD_CMD_CAT1_FLAG_ATTACK_AIR_LW, *FIGHTER_COMMAND_ATTACK_AIR_KIND_LW),
                   (*FIGHTER_PAD_CMD_CAT1_FLAG_ATTACK_AIR_F, *FIGHTER_COMMAND_ATTACK_AIR_KIND_F),
                   (*FIGHTER_PAD_CMD_CAT1_FLAG_ATTACK_AIR_B, *FIGHTER_COMMAND_ATTACK_AIR_KIND_B),
                   (*FIGHTER_PAD_CMD_CAT1_FLAG_ATTACK_AIR_N, *FIGHTER_COMMAND_ATTACK_AIR_KIND_N)] {
        if cat & f != 0 {
            return Some(k);
        }
    }
    let pressed = cat & (*FIGHTER_PAD_CMD_CAT1_FLAG_ATTACK_N | *FIGHTER_PAD_CMD_CAT1_FLAG_ATTACK_S3
        | *FIGHTER_PAD_CMD_CAT1_FLAG_ATTACK_HI3 | *FIGHTER_PAD_CMD_CAT1_FLAG_ATTACK_LW3
        | *FIGHTER_PAD_CMD_CAT1_FLAG_ATTACK_S4 | *FIGHTER_PAD_CMD_CAT1_FLAG_ATTACK_HI4
        | *FIGHTER_PAD_CMD_CAT1_FLAG_ATTACK_LW4) != 0;
    if !pressed {
        return None;
    }
    let (sx, sy) = stick(boma);
    Some(if sy > STICK_Y { *FIGHTER_COMMAND_ATTACK_AIR_KIND_HI } else if sy < -STICK_Y { *FIGHTER_COMMAND_ATTACK_AIR_KIND_LW }
         else if sx > STICK_X { *FIGHTER_COMMAND_ATTACK_AIR_KIND_F } else if sx < -STICK_X { *FIGHTER_COMMAND_ATTACK_AIR_KIND_B }
         else { *FIGHTER_COMMAND_ATTACK_AIR_KIND_N })
}

/// hit or shield contact made by this object this frame
pub unsafe fn contact(boma: Boma) -> bool {
    let mask = *COLLISION_KIND_MASK_HIT | *COLLISION_KIND_MASK_SHIELD;
    AttackModule::is_infliction_status(boma, mask) || AttackModule::is_infliction(boma, mask)
}

/// projectile state slots: each live projectile owns one, keyed on its module accessor
pub struct Slots<const N: usize>(pub [usize; N]);

impl<const N: usize> Slots<N> {
    pub fn claim(&mut self, w: Boma) -> usize {
        let a = w as usize;
        let k = self.0.iter().position(|&x| x == a || x == 0).unwrap_or(0);
        self.0[k] = a;
        k
    }
    pub fn find(&self, w: Boma) -> usize {
        self.0.iter().position(|&x| x == w as usize).unwrap_or(0)
    }
    pub fn free(&mut self, k: usize) {
        self.0[k] = 0;
    }
}

/// remove a projectile (the fireball clone's own "remove" event)
pub unsafe fn remove_weapon(weapon: &mut L2CWeaponCommon) {
    notify_event_msc_cmd!(weapon, Hash40::new_raw(0x199c462b5d));
}

/// a green flame burst at a world position (from status code)
pub unsafe fn burst(boma: Boma, pos: Vector3f, size: f32) {
    let (fx, c) = flame(boma);
    let h = EffectModule::req(boma, fx, &pos, &Vector3f { x: 0.0, y: 0.0, z: 0.0 }, size, 0, 0, false, 0);
    EffectModule::set_rgb(boma, h as u32, c.0, c.1, c.2);
}

// ================================================================ script timing
pub unsafe fn at(agent: &mut L2CAgentBase, f: f32) {
    frame(agent.lua_state_agent, f);
}

pub unsafe fn clear(agent: &mut L2CAgentBase) {
    if macros::is_excute(agent) {
        AttackModule::clear_all(agent.module_accessor);
    }
}

pub unsafe fn flag(agent: &mut L2CAgentBase, f: f32, on: bool, id: i32) {
    at(agent, f);
    if macros::is_excute(agent) {
        if on {
            WorkModule::on_flag(agent.module_accessor, id);
        } else {
            WorkModule::off_flag(agent.module_accessor, id);
        }
    }
}

pub unsafe fn se(agent: &mut L2CAgentBase, f: f32, name: &str) {
    at(agent, f);
    if macros::is_excute(agent) {
        macros::PLAY_SE(agent, Hash40::new(name));
    }
}

/// Terry's attack statuses (still used by Ash's normals) allow special cancels once this is on
pub unsafe fn special_cancel(agent: &mut L2CAgentBase, f: f32) {
    flag(agent, f, true, *FIGHTER_DOLLY_STATUS_ATTACK_WORK_FLAG_HIT_CANCEL);
}

/// expression: slope, a no-hit rumble just before the strike, the hit rumble on it
pub unsafe fn expr(agent: &mut L2CAgentBase, hit: f32, strong: bool) {
    if macros::is_excute(agent) {
        slope!(agent, *MA_MSC_CMD_SLOPE_SLOPE, *SLOPE_STATUS_LR);
    }
    at(agent, (hit - 2.0).max(1.0));
    if macros::is_excute(agent) {
        ControlModule::set_rumble(agent.module_accessor,
                                  Hash40::new(if strong { "rbkind_nohitl" } else { "rbkind_nohitm" }), 0, false,
                                  0x50000000);
    }
    at(agent, hit);
    if macros::is_excute(agent) {
        macros::RUMBLE_HIT(agent, Hash40::new(if strong { "rbkind_attackl" } else { "rbkind_attackm" }), 0);
    }
}

// ================================================================ hitboxes
/// damage, angle, knockback growth / fixed / base, hitlag multiplier, sound level / kind, region, facing check
#[derive(Clone, Copy)]
pub struct H {
    pub dmg: f32,
    pub ang: u64,
    pub kbg: i32,
    pub fkb: i32,
    pub bkb: i32,
    pub lag: f32,
    pub lvl: i32,
    pub snd: i32,
    pub reg: i32,
    pub lr: i32,
    /// weight-independent knockback
    pub sw: bool,
}

pub unsafe fn punch(dmg: f32, ang: u64, kbg: i32, fkb: i32, bkb: i32, lvl: i32) -> H {
    H { dmg, ang, kbg, fkb, bkb, lag: 1.0, lvl, snd: *COLLISION_SOUND_ATTR_PUNCH, reg: *ATTACK_REGION_PUNCH,
        lr: *ATTACK_LR_CHECK_F, sw: false }
}

pub unsafe fn kick(dmg: f32, ang: u64, kbg: i32, fkb: i32, bkb: i32, lvl: i32) -> H {
    H { snd: *COLLISION_SOUND_ATTR_KICK, reg: *ATTACK_REGION_KICK, ..punch(dmg, ang, kbg, fkb, bkb, lvl) }
}

/// one hitbox on `bone` at (x, y, z) in that bone's space; `to` = capsule end
unsafe fn attack(agent: &mut L2CAgentBase, id: u64, bone: &str, h: H, size: f32, p: (f32, f32, f32),
                 to: Option<(f32, f32, f32)>) {
    macros::ATTACK(agent, id, 0, Hash40::new(bone), h.dmg, h.ang, h.kbg, h.fkb, h.bkb, size, p.0, p.1, p.2,
                   to.map(|t| t.0), to.map(|t| t.1), to.map(|t| t.2), h.lag, 1.0, *ATTACK_SETOFF_KIND_ON, h.lr, h.sw,
                   0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA,
                   *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"),
                   h.lvl, h.snd, h.reg);
}

pub unsafe fn atk(agent: &mut L2CAgentBase, id: u64, bone: &str, h: H, size: f32, x: f32, y: f32, z: f32) {
    attack(agent, id, bone, h, size, (x, y, z), None);
}

/// a capsule on "top" (y up, z forward) from (y, z) to (y2, z2)
pub unsafe fn line(agent: &mut L2CAgentBase, id: u64, h: H, size: f32, y: f32, z: f32, y2: f32, z2: f32) {
    attack(agent, id, "top", h, size, (0.0, y, z), Some((0.0, y2, z2)));
}

/// fist (hand + 1) and forearm (arm + 1.4; ArmL -> HandL = 2.75)
pub unsafe fn arm(agent: &mut L2CAgentBase, id: u64, side: &str, h: H, fist: f32) {
    let (hand, fore) = if side == "l" { ("handl", "arml") } else { ("handr", "armr") };
    atk(agent, id, hand, h, fist, 1.0, 0.0, 0.0);
    atk(agent, id + 1, fore, h, fist * 0.8, 1.4, 0.0, 0.0);
}

/// foot (knee + 5.3 = the foot bone) and shin (knee + 2.5)
pub unsafe fn leg(agent: &mut L2CAgentBase, id: u64, side: &str, h: H, foot: f32) {
    let knee = if side == "l" { "kneel" } else { "kneer" };
    atk(agent, id, knee, h, foot, 5.3, 0.0, 0.0);
    atk(agent, id + 1, knee, h, foot * 0.8, 2.5, 0.0, 0.0);
}

// ================================================================ throws (his throws + the climax)
/// the launch (ATTACK_ABS THROW, hit sound `snd`) + the usual catch attack, set on frame 1
pub unsafe fn launch(agent: &mut L2CAgentBase, dmg: f32, ang: u64, kbg: i32, bkb: i32, snd: i32) {
    if macros::is_excute(agent) {
        macros::ATTACK_ABS(agent, *FIGHTER_ATTACK_ABSOLUTE_KIND_THROW, 0, dmg, ang, kbg, 0, bkb, 0.0, 1.0,
                           *ATTACK_LR_CHECK_F, 0.0, true, Hash40::new("collision_attr_normal"),
                           *ATTACK_SOUND_LEVEL_M, snd, *ATTACK_REGION_THROW);
        macros::ATTACK_ABS(agent, *FIGHTER_ATTACK_ABSOLUTE_KIND_CATCH, 0, 3.0, 361, 100, 0, 60, 0.0, 1.0,
                           *ATTACK_LR_CHECK_F, 0.0, true, Hash40::new("collision_attr_normal"),
                           *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_NONE, *ATTACK_REGION_THROW);
    }
}

/// a hit on the held opponent only (on the Throw bone = where they hang), cleared 2 frames later
pub unsafe fn held_hit(agent: &mut L2CAgentBase, f: f32, h: H) {
    at(agent, f);
    if macros::is_excute(agent) {
        atk(agent, 0, "throw", h, 6.0, 0.0, 0.0, 0.0);
        AttackModule::set_catch_only_all(agent.module_accessor, true, false);
    }
    at(agent, f + 2.0);
    clear(agent);
}

/// the opponent is let go (launched)
pub unsafe fn release(agent: &mut L2CAgentBase, f: f32) {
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

// ================================================================ effects (Terry's conventions, on Ash's limbs / frames)
pub unsafe fn fx_speedline(agent: &mut L2CAgentBase, f: f32, y: f32, z: f32, rx: f32, ry: f32, size: f32) {
    at(agent, f);
    if macros::is_excute(agent) {
        macros::EFFECT_FOLLOW_FLIP_ALPHA(agent, Hash40::new("sys_attack_speedline"), Hash40::new("sys_attack_speedline"),
                                         Hash40::new("top"), 0, y, z, rx, ry, 0, size, true, *EF_FLIP_YZ, 0.6);
    }
}

pub unsafe fn fx_impact(agent: &mut L2CAgentBase, f: f32, y: f32, z: f32, size: f32) {
    at(agent, f);
    if macros::is_excute(agent) {
        macros::EFFECT_FOLLOW_FLIP_ALPHA(agent, Hash40::new("sys_attack_impact"), Hash40::new("sys_attack_impact"),
                                         Hash40::new("top"), 0, y, z, 0, 0, 0, size, true, *EF_FLIP_YZ, 0.6);
    }
}

/// Terry's swing arc
pub unsafe fn fx_arc(agent: &mut L2CAgentBase, f: f32, pos: (f32, f32, f32), rot: (f32, f32, f32), size: f32,
                     rate: f32) {
    at(agent, f);
    if macros::is_excute(agent) {
        macros::EFFECT_FOLLOW_FLIP_ALPHA(agent, Hash40::new("dolly_attack_arc3"), Hash40::new("dolly_attack_arc3"),
                                         Hash40::new("top"), pos.0, pos.1, pos.2, rot.0, rot.1, rot.2, size, true,
                                         *EF_FLIP_YZ, 0.6);
        macros::LAST_EFFECT_SET_RATE(agent, rate);
    }
}

/// green fire following a bone, offset (y, z) on it
pub unsafe fn fire_on(agent: &mut L2CAgentBase, f: f32, bone: &str, y: f32, z: f32, size: f32) {
    at(agent, f);
    if macros::is_excute(agent) {
        let (fx, c) = flame(agent.module_accessor);
        macros::EFFECT_FOLLOW(agent, fx, Hash40::new(bone), 0, y, z, 0, 0, 0, size, true);
        macros::LAST_EFFECT_SET_COLOR(agent, c.0, c.1, c.2);
    }
}

/// green fire left where the bone is (it doesn't follow); `rate` > 1 = burns out sooner
pub unsafe fn fire_drop(agent: &mut L2CAgentBase, f: f32, bone: &str, y: f32, size: f32, rate: f32) {
    at(agent, f);
    if macros::is_excute(agent) {
        let (fx, c) = flame(agent.module_accessor);
        macros::EFFECT(agent, fx, Hash40::new(bone), 0, y, 0, 0, 0, 0, size, 0, 0, 0, 0, 0, 0, true);
        macros::LAST_EFFECT_SET_COLOR(agent, c.0, c.1, c.2);
        if rate != 1.0 {
            macros::LAST_EFFECT_SET_RATE(agent, rate);
        }
    }
}

pub unsafe fn dust(agent: &mut L2CAgentBase, f: f32, z: f32) {
    at(agent, f);
    if macros::is_excute(agent) {
        macros::LANDING_EFFECT(agent, Hash40::new("sys_atk_smoke"), Hash40::new("top"), 0, 0, z, 0, 0, 0, 0.8, 0, 0,
                               0, 0, 0, 0, false);
    }
}

/// the flash a smash attack gives when its charge window opens
pub unsafe fn fx_smash_flash(agent: &mut L2CAgentBase, f: f32, y: f32) {
    at(agent, f);
    if macros::is_excute(agent) {
        macros::EFFECT(agent, Hash40::new("sys_smash_flash"), Hash40::new("top"), 0, y, 4, 0, 0, 0, 1.0, 0, 0, 0, 0,
                       0, 0, true);
    }
}

pub unsafe fn fx_run_smoke(agent: &mut L2CAgentBase, f: f32, z: f32, size: f32) {
    at(agent, f);
    if macros::is_excute(agent) {
        macros::FOOT_EFFECT(agent, Hash40::new("sys_run_smoke"), Hash40::new("top"), 0, 0, z, 0, 0, 0, size, 0, 0, 0,
                            0, 0, 0, false);
    }
}

// ================================================================ swing trails
// AFTER_IMAGE4 with Ash's own texture on BOTH layers (tex_ash_trail_green / _dark in Terry's shared effect dir,
// shipped with the mod): a grey / pale second texture read as a separate white trail, a blank one hid the
// whole trail. A trail keeps WORLD positions.
// Green costumes: TRAIL_BLEND_BLEND_SRC_ONE (premultiplied "over" blending, premultiplied textures) -
// TRAIL_BLEND_ALPHA ADDED the trail on top (the green looked darker / different per costume, black never showed).
// Dark costumes: a near-white texture SUBTRACTED from the scene (TRAIL_BLEND_SUB).
pub unsafe fn trail_seg(agent: &mut L2CAgentBase, bone: &str, a: (f32, f32, f32), b: (f32, f32, f32), len: u64) {
    let dark = is_dark(agent.module_accessor);
    let tex = Hash40::new(if dark { "tex_ash_trail_dark" } else { "tex_ash_trail_green" });
    macros::AFTER_IMAGE4_ON_arg29(agent, tex, tex, len,
                                  Hash40::new(bone), a.0, a.1, a.2, Hash40::new(bone), b.0, b.1, b.2, true,
                                  Hash40::new("null"), Hash40::new(bone), 0, 0, 0, 0, 0, 0, 1, 0, *EFFECT_AXIS_X, 0,
                                  if dark { *TRAIL_BLEND_SUB } else { *TRAIL_BLEND_BLEND_SRC_ONE },
                                  101, *TRAIL_CULL_NONE, 1.3, 0.1);
}

/// a trail along a limb from frame f: "legl" / "legr" (shin -> foot), "arml" / "armr" (forearm -> fist).
/// `wide` (aerials): from the thigh line / elbow, one frame longer
pub unsafe fn trail(agent: &mut L2CAgentBase, f: f32, limb: &str, len: u64, wide: bool) {
    at(agent, f);
    if macros::is_excute(agent) {
        let (bone, a, b) = match limb {
            "legl" => ("kneel", if wide { -1.5 } else { 0.6 }, if wide { 7.6 } else { 7.2 }),
            "legr" => ("kneer", if wide { -1.5 } else { 0.6 }, if wide { 7.6 } else { 7.2 }),
            "arml" => ("arml", if wide { -1.6 } else { -0.4 }, if wide { 5.0 } else { 4.6 }),
            _ => ("armr", if wide { -1.6 } else { -0.4 }, if wide { 5.0 } else { 4.6 }),
        };
        trail_seg(agent, bone, (a, 0.0, 0.0), (b, 0.0, 0.0), len + wide as u64);
    }
}

pub unsafe fn trail_off(agent: &mut L2CAgentBase, f: f32) {
    at(agent, f);
    if macros::is_excute(agent) {
        macros::AFTER_IMAGE_OFF(agent, 3);
    }
}

/// the side (+1 / -1 in x) the NEAREST other fighter is on (battle objects 0-7 = the fighters; null / inactive /
/// non-fighter / his own entry skipped), else Terry's 1v1 opponent value (as his own code last set it); None = no one
/// around
pub unsafe fn opponent_side(boma: Boma) -> Option<f32> {
    use smash::app::sv_battle_object as bo;
    let me = WorkModule::get_int(boma, *FIGHTER_INSTANCE_WORK_ID_INT_ENTRY_ID);
    let x = PostureModule::pos_x(boma);
    let mut nearest: Option<f32> = None;
    for id in 0..8u32 {
        if bo::is_null(id) || !bo::is_active(id) || bo::category(id) != *BATTLE_OBJECT_CATEGORY_FIGHTER
            || bo::entry_id(id) == me
        {
            continue;
        }
        let dx = PostureModule::pos_x(bo::module_accessor(id)) - x;
        if nearest.map_or(true, |n| dx.abs() < n.abs()) {
            nearest = Some(dx);
        }
    }
    if let Some(dx) = nearest.filter(|d| d.abs() > 0.5) {
        return Some(dx.signum());
    }
    let o = WorkModule::get_float(boma, *FIGHTER_SPECIAL_COMMAND_USER_INSTANCE_WORK_ID_FLOAT_OPPONENT_LR_1ON1);
    (o.abs() > 0.5).then(|| o.signum())
}

/// hit, grabbed, frozen, KO'd and the like (the statuses that take control away from him)
pub unsafe fn hurt(st: i32) -> bool {
    [*FIGHTER_STATUS_KIND_DAMAGE, *FIGHTER_STATUS_KIND_DAMAGE_AIR, *FIGHTER_STATUS_KIND_DAMAGE_FLY,
     *FIGHTER_STATUS_KIND_DAMAGE_FLY_ROLL, *FIGHTER_STATUS_KIND_DAMAGE_FLY_METEOR,
     *FIGHTER_STATUS_KIND_CAPTURE_PULLED, *FIGHTER_STATUS_KIND_SHIELD_BREAK_FLY, *FIGHTER_STATUS_KIND_BURY,
     *FIGHTER_STATUS_KIND_ICE, *FIGHTER_STATUS_KIND_DAMAGE_SLEEP_START, *FIGHTER_STATUS_KIND_DAMAGE_SONG_START,
     *FIGHTER_STATUS_KIND_DEAD, *FIGHTER_STATUS_KIND_REBIRTH].contains(&st)
}
