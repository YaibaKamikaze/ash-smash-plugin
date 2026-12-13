//! Ash Crimson (KOF XV) on Terry (`dolly`) added slots c56-c63.
//!
//! CSS: entries ADDED at runtime through the CSK Collection API (no whole ui_chara_db / ui_layout_db / msg_name
//! files, so no conflicts with other own-slot mods); names from ui/message/msg_name.xmsbt.
//! Gameplay: one Smashline agent for dolly GATED to c56-c63 (set_costume) - Terry and everyone else keep their own
//! code. No hooks. Modules: normals (scripts), phase2 (normal cancels / chains), gates (what may start: no command inputs, once-per-airtime specials), facing (Terry's own 1-on-1 turning;
//! the rolls' Pre), nivose (up-B), ventose (neutral-B), germinal (side-B), genie (down-B, ground) + dive (down-B, air),
//! climax (Final Smash: Terry's own Final Smash with KOF's climax motions / cameras, Terry's effects in Ash's colour,
//! his voice), grabs (Ganon's), throws, common (shared helpers).
//! One per-frame callback (frame) runs every module's per-frame part.
#![feature(proc_macro_hygiene)]
#![allow(non_snake_case, unused_unsafe, static_mut_refs)]

mod common;
mod dive;
mod climax;
mod gates;
mod genie;
mod germinal;
mod grabs;
mod nivose;
mod normals;
mod phase2;
mod facing;
mod throws;
mod ventose;

use std::collections::HashMap;

use smash::hash40;
use the_csk_collection_api as csk;

/// First added Terry slot used by Ash (costume N on the CSS = fighter/dolly/c(56+N)).
const COLOR_START: u8 = 56;
const COLORS: u8 = 8;
/// After Spawn (100) so both own-slot characters keep their own spot at the end of the CSS.
const DISP_ORDER: i8 = 101;

fn register_css() {
    let ui_chara = hash40("ui_chara_prettyboy");
    let ui_series = hash40("ui_series_kof");

    // his own series: KOF (Terry's is Fatal Fury); its icon = ui/replace/series/series_0|1/series_*_kof.bntx
    // named after name_id like the chara files
    csk::add_series_db_entry_info(csk::SeriesDatabaseEntry {
        ui_series_id: ui_series,
        clone_from_ui_series_id: Some(hash40("ui_series_fatalfury")),
        name_id: csk::StringType::Overwrite(csk::CStrCSK::new("kof")),
        shown_as_series_in_directory: csk::BoolType::Overwrite(false),
        is_dlc: csk::BoolType::Overwrite(false),
        is_patch: csk::BoolType::Overwrite(false),
        ..Default::default()
    });

    csk::add_chara_db_entry_info(csk::CharacterDatabaseEntry {
        ui_chara_id: ui_chara,
        clone_from_ui_chara_id: Some(hash40("ui_chara_dolly")),
        name_id: csk::StringType::Overwrite(csk::CStrCSK::new("prettyboy")),
        ui_series_id: csk::Hash40Type::Overwrite(ui_series),
        // no extra help pages: Terry's two are about his GO supers, which Ash doesn't have (gates.rs)
        ext_skill_page_num: csk::SignedByteType::Overwrite(0),
        disp_order: csk::SignedByteType::Optional(Some(DISP_ORDER)),
        color_num: csk::UnsignedByteType::Overwrite(COLORS),
        // Terry is DLC (is_dlc / is_patch / shop_item_tag "sb-05"): a clone keeps that and the game hides entries it
        // has no DLC record for -> plain base-game flags (Spawn / Armstrong clone Ganondorf = already base game).
        is_dlc: csk::BoolType::Overwrite(false),
        is_patch: csk::BoolType::Overwrite(false),
        shop_item_tag: csk::Hash40Type::Overwrite(hash40("")),
        extra_index_maps: csk::UnsignedByteMap::Overwrite(HashMap::from([(
            hash40("color_start_index"),
            csk::UnsignedByteType::Overwrite(COLOR_START),
        )])),
        // the announcer's call for every colour: sound/bank/narration/vc_narration_characall_prettyboy.wav
        // (the CSK Collection adds it to the announcer bank)
        extra_hash_maps: csk::Hash40Map::Overwrite(
            (0..COLORS)
                .map(|c| (hash40(&format!("characall_label_c{:02}", c)),
                          csk::Hash40Type::Overwrite(hash40("vc_narration_characall_prettyboy"))))
                .collect(),
        ),
        ..Default::default()
    });

    // Terry has ONE layout entry (ui_chara_dolly_00) for all colours -> one for Ash as well.
    csk::add_chara_layout_db_entry_info(csk::CharacterLayoutDatabaseEntry {
        ui_layout_id: hash40("ui_chara_prettyboy_00"),
        clone_from_ui_layout_id: Some(hash40("ui_chara_dolly_00")),
        ui_chara_id: csk::Hash40Type::Overwrite(ui_chara),
        ..Default::default()
    });

    csk::allow_ui_chara_hash_online(ui_chara);
}

/// every frame, in this order
unsafe extern "C" fn frame(fighter: &mut smash::lua2cpp::L2CFighterCommon) {
    gates::frame(fighter);
    phase2::frame(fighter);
    nivose::frame(fighter);
    ventose::frame(fighter);
    germinal::frame(fighter);
    genie::frame(fighter);
}

#[skyline::main(name = "ash_plugin")]
pub fn main() {
    register_css();
    // the projectiles (cloned weapons) before the agents
    ventose::install_weapon();
    genie::install_weapon();
    climax::install_burst();
    let mut agent = smashline::Agent::new("dolly");
    agent.set_costume(common::ash_costumes());
    agent.on_line(smashline::Main, frame);
    normals::install(&mut agent);
    gates::install(&mut agent);
    nivose::install(&mut agent);
    facing::install(&mut agent);
    grabs::install(&mut agent);
    throws::install(&mut agent);
    ventose::install(&mut agent);
    germinal::install(&mut agent);
    genie::install(&mut agent);
    dive::install(&mut agent);
    climax::install(&mut agent);
    agent.install();
}
