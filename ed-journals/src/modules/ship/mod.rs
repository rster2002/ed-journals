//! Contains everything that has to do with ships, including the different types of ships, but also
//! the different modules that can be equipped.
//!
//! You usually want to use one of the top-level models like:
//! * [ShipType](crate::ship::ShipType) for parsing which type of ship is being used.
//! * [ShipModule](crate::ship::ShipModule) for parsing any kind of ship module, including optional- and core internals,
//!   full-sized hardpoints and utility modules, hulls and cosmetics and some internal modules which
//!   are not modules which can be outfitted, but they may appear in some of the journal logs.
//! * [FighterType](crate::ship::FighterType) and [SRVType](crate::ship::SRVType) are small enums to specify their respective variants.

pub use models::blueprint::Blueprint;
pub use models::blueprint_modifier::BlueprintModifier;
pub use models::fighter_loadout::FighterLoadout;
pub use models::fighter_type::FighterType;
pub use models::ship_module::module_rating::ModuleRating;
pub use models::ship_module::module_rating::ModuleRatingError;
pub use models::ship_module::ship_bobble::ShipBobble;
pub use models::ship_module::ship_bobble::ShipBobbleError;
pub use models::ship_module::ship_cockpit_module::ShipCockpitModule;
pub use models::ship_module::ship_cockpit_module::ShipCockpitModuleError;
pub use models::ship_module::ship_decal::ShipDecal;
pub use models::ship_module::ship_decal::ShipDecalError;
pub use models::ship_module::ship_engine_color::ShipEngineColor;
pub use models::ship_module::ship_engine_color::ShipEngineColorError;
pub use models::ship_module::ship_hardpoint_module::hardpoint_module::HardpointModule;
pub use models::ship_module::ship_hardpoint_module::hardpoint_mounting::HardpointMounting;
pub use models::ship_module::ship_hardpoint_module::hardpoint_size::HardpointClass;
pub use models::ship_module::ship_hardpoint_module::hardpoint_size::HardpointSizeError;
pub use models::ship_module::ship_hardpoint_module::hardpoint_type::HardpointType;
pub use models::ship_module::ship_hardpoint_module::ShipHardpointModule;
pub use models::ship_module::ship_hardpoint_module::ShipHardpointModuleError;
pub use models::ship_module::ship_internal_module::armor_rating::ArmorRating;
pub use models::ship_module::ship_internal_module::armor_rating::ArmorRatingError;
pub use models::ship_module::ship_internal_module::armor_module::ArmorModule;
pub use models::ship_module::ship_internal_module::armor_module::ArmorModuleError;
pub use models::ship_module::ship_internal_module::internal_module::InternalModule;
pub use models::ship_module::ship_internal_module::internal_type::InternalType;
pub use models::ship_module::ship_internal_module::ShipInternalModule;
pub use models::ship_module::ship_internal_module::ShipInternalModuleError;
pub use models::ship_module::ship_kit_module::ShipKitModule;
pub use models::ship_module::ship_kit_module::ShipKitModuleError;
pub use models::ship_module::ship_nameplate::ShipNameplate;
pub use models::ship_module::ship_nameplate::ShipNameplateError;
pub use models::ship_module::ship_paint_job::ShipPaintJob;
pub use models::ship_module::ship_paint_job::ShipPaintJobError;
pub use models::ship_module::ship_string_lights::ShipStringLights;
pub use models::ship_module::ship_string_lights::ShipStringLightsError;
pub use models::ship_module::ship_voicepack::ShipVoicepack;
pub use models::ship_module::ship_voicepack::ShipVoicepackError;
pub use models::ship_module::ship_weapon_color::ShipWeaponColor;
pub use models::ship_module::ship_weapon_color::ShipWeaponColorError;
pub use models::ship_module::ShipModule;
pub use models::ship_slot::core_slot::CoreSlot;
pub use models::ship_slot::ShipSlot;
pub use models::ship_slot::ShipSlotError;
pub use models::ship_slot::ShipSlotKind;
pub use models::ship_type::ShipType;
pub use models::ship_type::ShipTypeError;
pub use models::srv_type::SRVType;

mod models;
