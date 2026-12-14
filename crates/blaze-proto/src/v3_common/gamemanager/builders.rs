//! Wire builders and formatters for Blaze 3.15 `GameManager` (`0x0004`).

use std::collections::BTreeMap;
use std::net::Ipv4Addr;

use crate::heat2::{TdfStruct, TdfValue, WireType};
use crate::v3_common::dirty_net_hash;
use crate::v3_common::user_sessions::IpAddress;

use super::catalog::*;
use super::requests::{CreateGameRequest, GenericRulePrefs, PlayerConnectionStatus};

/// Generates the `GameManager` wire builders and `ReplicatedGamePlayer` whose schema differs
/// between Blaze 3.15 (`u32` game/MM IDs) and Blaze 3.19 (`u64` game/MM IDs) only in ID widths.
macro_rules! define_gm_gid_builders {
    ($id:ty, $with_id:ident, $usid:ty, $with_usid:ident, $setup_usid:ty, $with_setup_usid:ident) => {
        pub fn encode_matchmaking_setup_reason(
            msid: $id,
            rslt: i64,
            usid: $setup_usid,
            fit_score: u32,
            max_fit_score: u32,
        ) -> $crate::heat2::TdfValue {
            $crate::heat2::TdfValue::union_struct(
                SETUP_REASON_MATCHMAKING,
                $crate::heat2::TdfStruct::new()
                    .with_u32("FIT", fit_score)
                    .with_u32("MAXF", max_fit_score)
                    .$with_id("MSID", msid)
                    .with_i64("RSLT", rslt)
                    .$with_setup_usid("USID", usid),
            )
        }

        pub fn encode_indirect_matchmaking_setup_reason(
            grid: (u16, u16, i64),
            msid: $id,
            rslt: i64,
            usid: $setup_usid,
            fit_score: u32,
            max_fit_score: u32,
        ) -> $crate::heat2::TdfValue {
            $crate::heat2::TdfValue::union_struct(
                SETUP_REASON_INDIRECT_MATCHMAKING,
                $crate::heat2::TdfStruct::new()
                    .with_u32("FIT", fit_score)
                    .with_object_id("GRID", grid.0, grid.1, grid.2)
                    .with_u32("MAXF", max_fit_score)
                    .$with_id("MSID", msid)
                    .with_i64("RPVC", 0)
                    .with_i64("RSLT", rslt)
                    .$with_setup_usid("USID", usid),
            )
        }

        /// Complete 15-field `GameManager::ReplicatedGamePlayer`.
        #[derive(Debug, Clone)]
        pub struct ReplicatedGamePlayer {
            pub custom_data: Vec<u8>,
            pub external_id: i64,
            pub gid: $id,
            pub locale: u32,
            pub name: String,
            pub attributes: std::collections::BTreeMap<String, String>,
            pub pid: i64,
            pub network_addr: $crate::heat2::TdfValue,
            pub slot_id: u8,
            pub slot_type: i64,
            pub state: i64,
            pub team_index: u16,
            /// Join timestamp in Unix microseconds (positive values `< 10^13` are treated as seconds
            /// and scaled to microseconds).
            pub join_time: i64,
            pub user_group_id: Option<(u16, u16, i64)>,
            pub uid: i64,
        }

        impl Default for ReplicatedGamePlayer {
            fn default() -> Self {
                Self {
                    custom_data: Vec::new(),
                    external_id: 0,
                    gid: 0,
                    locale: 0,
                    name: String::new(),
                    attributes: std::collections::BTreeMap::new(),
                    pid: 0,
                    network_addr: $crate::heat2::TdfValue::unset_union(),
                    slot_id: 0,
                    slot_type: SLOT_PUBLIC,
                    state: PLAYER_STATE_ACTIVE_CONNECTING,
                    team_index: 0,
                    join_time: 0,
                    user_group_id: None,
                    uid: 0,
                }
            }
        }

        impl ReplicatedGamePlayer {
            pub fn encode_tdf(&self) -> $crate::heat2::TdfStruct {
                let (ug_c, ug_t, ug_id) = self.user_group_id.unwrap_or((0, 0, 0));
                let time_us = if self.join_time > 0 && self.join_time < 10_000_000_000_000 {
                    self.join_time.saturating_mul(1_000_000)
                } else {
                    self.join_time
                };
                $crate::heat2::TdfStruct::new()
                    .with_blob("BLOB", self.custom_data.clone())
                    .with_i64("EXID", self.external_id)
                    .$with_id("GID", self.gid)
                    .with_u32("LOC", self.locale)
                    .with_str("NAME", &self.name)
                    .with_str_btree("PATT", &self.attributes)
                    .with_i64("PID", self.pid)
                    .with("PNET", self.network_addr.clone())
                    .with_u8("SID", self.slot_id)
                    .with_i64("SLOT", self.slot_type)
                    .with_i64("STAT", self.state)
                    .with_u16("TIDX", self.team_index)
                    .with_time_us("TIME", time_us)
                    .with_object_id("UGID", ug_c, ug_t, ug_id)
                    .with_i64("UID", self.uid)
            }
        }

        /// `CreateGameResponse` / `DestroyGameResponse` (`GID`).
        pub fn build_game_id_response(gid: $id) -> $crate::heat2::TdfStruct {
            $crate::heat2::TdfStruct::new().$with_id("GID", gid)
        }

        /// `JoinGameResponse` (`GID`, `JGS`).
        pub fn build_join_game_response(gid: $id, join_state: i64) -> $crate::heat2::TdfStruct {
            $crate::heat2::TdfStruct::new()
                .$with_id("GID", gid)
                .with_i64("JGS", join_state)
        }

        /// `StartMatchmakingResponse` (`MSID`).
        pub fn build_start_matchmaking_response(msid: $id) -> $crate::heat2::TdfStruct {
            $crate::heat2::TdfStruct::new().$with_id("MSID", msid)
        }

        /// `4:10` `NotifyMatchmakingFailed`.
        pub fn build_notify_matchmaking_failed(
            msid: $id,
            result: i64,
            user_session_id: $usid,
            max_fit_score: u32,
        ) -> $crate::heat2::TdfStruct {
            $crate::heat2::TdfStruct::new()
                .with_u32("MAXF", max_fit_score)
                .$with_id("MSID", msid)
                .with_i64("RSLT", result)
                .$with_usid("USID", user_session_id)
        }

        /// `4:12` `NotifyMatchmakingAsyncStatus` with complete [`MatchmakingAsyncStatusData`].
        pub fn build_notify_matchmaking_async_status_full(
            msid: $id,
            user_session_id: $usid,
            statuses: &[MatchmakingAsyncStatusData],
        ) -> $crate::heat2::TdfStruct {
            let asil = statuses
                .iter()
                .map(|st| $crate::heat2::TdfValue::Struct(st.encode_tdf()))
                .collect();
            $crate::heat2::TdfStruct::new()
                .with_list("ASIL", $crate::heat2::WireType::Struct, asil)
                .$with_id("MSID", msid)
                .$with_usid("USID", user_session_id)
        }

        /// Convenience `4:12` `NotifyMatchmakingAsyncStatus` builder.
        pub fn build_notify_matchmaking_async_status(
            msid: $id,
            user_session_id: $usid,
            num_games_inspected: u32,
            matched_sessions: u32,
            num_players_matched: u32,
            min_players: u32,
            max_players: u32,
        ) -> $crate::heat2::TdfStruct {
            let status = MatchmakingAsyncStatusData {
                create_game_status: Some((
                    EvaluatedStatus(EvaluatedStatus::CREATE_GAME_EVALUATED),
                    matched_sessions,
                    num_players_matched,
                )),
                find_game_num_games: Some(num_games_inspected),
                game_size_status: Some((min_players, max_players)),
                ..MatchmakingAsyncStatusData::default()
            };
            build_notify_matchmaking_async_status_full(msid, user_session_id, &[status])
        }

        /// `4:15` `NotifyGameCreated`.
        pub fn build_notify_game_created(gid: $id) -> $crate::heat2::TdfStruct {
            $crate::heat2::TdfStruct::new().$with_id("GID", gid)
        }

        /// `4:16` `NotifyGameRemoved`.
        pub fn build_notify_game_removed(gid: $id, reason: i64) -> $crate::heat2::TdfStruct {
            $crate::heat2::TdfStruct::new()
                .$with_id("GID", gid)
                .with_i64("REAS", reason)
        }

        /// `4:21` `NotifyPlayerJoining`, `4:23` `NotifyPlayerJoiningQueue`,
        /// `4:24` `NotifyPlayerPromotedFromQueue`, `4:25` `NotifyPlayerClaimingReservation`.
        pub fn build_notify_player_joining(
            gid: $id,
            player: $crate::heat2::TdfStruct,
        ) -> $crate::heat2::TdfStruct {
            $crate::heat2::TdfStruct::new()
                .$with_id("GID", gid)
                .with_struct("PDAT", player)
        }

        /// `4:30` `NotifyPlayerJoinCompleted`.
        pub fn build_notify_player_join_completed(gid: $id, pid: i64) -> $crate::heat2::TdfStruct {
            $crate::heat2::TdfStruct::new()
                .$with_id("GID", gid)
                .with_i64("PID", pid)
        }

        /// `4:40` `NotifyPlayerRemoved`.
        pub fn build_notify_player_removed(
            gid: $id,
            pid: i64,
            reason: i64,
            cntx: u16,
        ) -> $crate::heat2::TdfStruct {
            $crate::heat2::TdfStruct::new()
                .with_u16("CNTX", cntx)
                .$with_id("GID", gid)
                .with_i64("PID", pid)
                .with_i64("REAS", reason)
        }

        /// `4:60` `NotifyHostMigrationFinished`.
        pub fn build_notify_host_migration_finished(gid: $id) -> $crate::heat2::TdfStruct {
            $crate::heat2::TdfStruct::new().$with_id("GID", gid)
        }

        /// `4:70` `NotifyHostMigrationStart`.
        pub fn build_notify_host_migration_start(
            gid: $id,
            new_host_id: i64,
            migration_type: i64,
            new_host_slot: u8,
        ) -> $crate::heat2::TdfStruct {
            $crate::heat2::TdfStruct::new()
                .$with_id("GID", gid)
                .with_i64("HOST", new_host_id)
                .with_i64("PMIG", migration_type)
                .with_u8("SLOT", new_host_slot)
        }

        /// `4:71` `NotifyPlatformHostInitialized`.
        pub fn build_notify_platform_host_initialized(
            gid: $id,
            platform_host_slot: u8,
        ) -> $crate::heat2::TdfStruct {
            $crate::heat2::TdfStruct::new()
                .$with_id("GID", gid)
                .with_u8("PHST", platform_host_slot)
        }

        /// `4:80` `NotifyGameAttribChange`.
        pub fn build_notify_game_attrib_change(
            gid: $id,
            attrs: &std::collections::BTreeMap<String, String>,
        ) -> $crate::heat2::TdfStruct {
            $crate::heat2::TdfStruct::new()
                .with_str_btree("ATTR", attrs)
                .$with_id("GID", gid)
        }

        /// `4:90` `NotifyPlayerAttribChange`.
        pub fn build_notify_player_attrib_change(
            gid: $id,
            pid: i64,
            attrs: &std::collections::BTreeMap<String, String>,
        ) -> $crate::heat2::TdfStruct {
            $crate::heat2::TdfStruct::new()
                .with_str_btree("ATTR", attrs)
                .$with_id("GID", gid)
                .with_i64("PID", pid)
        }

        /// `4:95` `NotifyPlayerCustomDataChange`.
        pub fn build_notify_player_custom_data_change(
            gid: $id,
            pid: i64,
            cdat: &[u8],
        ) -> $crate::heat2::TdfStruct {
            $crate::heat2::TdfStruct::new()
                .with_blob("CDAT", cdat.to_vec())
                .$with_id("GID", gid)
                .with_i64("PID", pid)
        }

        /// `4:100` `NotifyGameStateChange`.
        pub fn build_notify_game_state_change(gid: $id, state: i64) -> $crate::heat2::TdfStruct {
            $crate::heat2::TdfStruct::new()
                .$with_id("GID", gid)
                .with_i64("GSTA", state)
        }

        /// `4:110` `NotifyGameSettingsChange`.
        pub fn build_notify_game_settings_change(
            gid: $id,
            settings: u32,
        ) -> $crate::heat2::TdfStruct {
            $crate::heat2::TdfStruct::new()
                .with_u32("ATTR", settings)
                .$with_id("GID", gid)
        }

        /// `4:111` `NotifyGameCapacityChange`.
        pub fn build_notify_game_capacity_change(
            gid: $id,
            pub_cap: u16,
            priv_cap: u16,
        ) -> $crate::heat2::TdfStruct {
            $crate::heat2::TdfStruct::new()
                .with_i64_list("CAP", [i64::from(pub_cap), i64::from(priv_cap)])
                .$with_id("GID", gid)
                .with_u16("TCAP", pub_cap.saturating_add(priv_cap))
        }

        /// `4:113` `NotifyGameReportingIdChange`.
        pub fn build_notify_game_reporting_id_change(
            gid: $id,
            game_reporting_id: u64,
        ) -> $crate::heat2::TdfStruct {
            $crate::heat2::TdfStruct::new()
                .$with_id("GID", gid)
                .with_u64("GRID", game_reporting_id)
        }

        /// `4:115` `NotifyGameSessionUpdated` (`GameSessionUpdatedNotification`).
        pub fn build_notify_game_session_updated(
            gid: $id,
            xnnc: &[u8],
            xses: &[u8],
        ) -> $crate::heat2::TdfStruct {
            $crate::heat2::TdfStruct::new()
                .$with_id("GID", gid)
                .with_blob("XNNC", xnnc.to_vec())
                .with_blob("XSES", xses.to_vec())
        }

        /// `4:116` `NotifyGamePlayerStateChange`.
        pub fn build_notify_game_player_state_change(
            gid: $id,
            pid: i64,
            state: i64,
        ) -> $crate::heat2::TdfStruct {
            $crate::heat2::TdfStruct::new()
                .$with_id("GID", gid)
                .with_i64("PID", pid)
                .with_i64("STAT", state)
        }

        /// `4:117` `NotifyGamePlayerTeamChange`.
        pub fn build_notify_game_player_team_change(
            gid: $id,
            pid: i64,
            team_index: u16,
        ) -> $crate::heat2::TdfStruct {
            $crate::heat2::TdfStruct::new()
                .$with_id("GID", gid)
                .with_i64("PID", pid)
                .with_u16("TIDX", team_index)
        }

        /// `4:118` `NotifyGameTeamIdChange`.
        pub fn build_notify_game_team_id_change(
            gid: $id,
            new_team_id: u16,
            old_team_id: u16,
            team_index: u16,
        ) -> $crate::heat2::TdfStruct {
            $crate::heat2::TdfStruct::new()
                .$with_id("GID", gid)
                .with_u16("NTID", new_team_id)
                .with_u16("OTID", old_team_id)
                .with_u16("TIDX", team_index)
        }

        /// `4:119` `NotifyProcessQueue`.
        pub fn build_notify_process_queue(gid: $id) -> $crate::heat2::TdfStruct {
            $crate::heat2::TdfStruct::new().$with_id("GID", gid)
        }

        /// `4:120` `NotifyPresenceModeChanged`.
        pub fn build_notify_presence_mode_changed(
            gid: $id,
            presence_mode: i64,
        ) -> $crate::heat2::TdfStruct {
            $crate::heat2::TdfStruct::new()
                .$with_id("GID", gid)
                .with_i64("PRES", presence_mode)
        }

        /// `4:201` `NotifyGameListUpdate`.
        pub fn build_notify_game_list_update(
            glid: u32,
            is_final_update: bool,
            removed_gids: &[$id],
            updated_matches: Vec<$crate::heat2::TdfValue>,
        ) -> $crate::heat2::TdfStruct {
            let mut s = $crate::heat2::TdfStruct::new()
                .with_bool("DONE", is_final_update)
                .with_u32("GLID", glid);
            if !removed_gids.is_empty() {
                s = s.with_i64_list("REMV", removed_gids.iter().map(|&id| id as i64));
            }
            if !updated_matches.is_empty() || removed_gids.is_empty() {
                s = s.with_list("UPDT", $crate::heat2::WireType::Struct, updated_matches);
            }
            s
        }

        /// `4:202` `NotifyAdminListChange` (`ALST`, `GID`, `OPER`, `UID`).
        pub fn build_notify_admin_list_change(
            gid: $id,
            admin_pid: i64,
            oper: i64,
            updater_uid: i64,
        ) -> $crate::heat2::TdfStruct {
            $crate::heat2::TdfStruct::new()
                .with_i64("ALST", admin_pid)
                .$with_id("GID", gid)
                .with_i64("OPER", oper)
                .with_i64("UID", updater_uid)
        }

        /// `4:220` `NotifyCreateDynamicDedicatedServerGame`.
        pub fn build_notify_create_dynamic_dedicated_server_game(
            req: &CreateGameRequest,
            machine_id: &str,
        ) -> $crate::heat2::TdfStruct {
            $crate::heat2::TdfStruct::new()
                .with_struct("GREQ", req.encode_tdf())
                .with_str("MID", machine_id)
        }

        /// `4:230` `NotifyGameNameChange`.
        pub fn build_notify_game_name_change(gid: $id, name: &str) -> $crate::heat2::TdfStruct {
            $crate::heat2::TdfStruct::new()
                .$with_id("GID", gid)
                .with_str("GNAM", name)
        }
    };
}
pub(crate) use define_gm_gid_builders;

// ============================================================================
// Complete 15-Member `MatchmakingAsyncStatusData`
// ============================================================================

#[derive(Debug, Clone, Default)]
pub struct GenericRuleStatus {
    pub name: String,
    pub matched_values: Vec<String>,
}

#[derive(Debug, Clone, Default)]
pub struct SkillRuleStatus {
    pub name: String,
    pub min_skill_accepted: i64,
    pub max_skill_accepted: i64,
}

#[derive(Debug, Clone, Default)]
pub struct UedRuleStatus {
    pub name: String,
    pub min_accepted: i64,
    pub max_accepted: i64,
    pub my_ued_value: i64,
}

#[derive(Debug, Clone, Default)]
pub struct MatchmakingAsyncStatusData {
    pub create_game_status: Option<(EvaluatedStatus, u32, u32)>,
    pub include_custom_status: bool,
    pub dnf_status: Option<(i64, i64)>,
    pub find_game_num_games: Option<u32>,
    pub geo_max_distance: Option<u32>,
    pub generic_rule_status: BTreeMap<String, GenericRuleStatus>,
    pub game_size_status: Option<(u32, u32)>,
    pub host_balance_status: Option<i64>,
    pub host_viability_status: Option<i64>,
    pub ping_site_values: Option<Vec<String>>,
    pub rank_rule_value: Option<u8>,
    pub skill_rule_status: BTreeMap<String, SkillRuleStatus>,
    pub team_size_status: Option<(u16, u16)>,
    pub ued_rule_status: BTreeMap<String, UedRuleStatus>,
    pub virtual_game_value: Option<u8>,
}

impl MatchmakingAsyncStatusData {
    pub fn encode_tdf(&self) -> TdfStruct {
        let mut s = TdfStruct::new();
        if let Some((evst, mmsn, nomp)) = self.create_game_status {
            s = s.with_struct(
                "CGS",
                TdfStruct::new()
                    .with_u32("EVST", evst.0)
                    .with_u32("MMSN", mmsn)
                    .with_u32("NOMP", nomp),
            );
        }
        if self.include_custom_status {
            s = s.with_struct("CUST", TdfStruct::new());
        }
        if let Some((mdnf, xdnf)) = self.dnf_status {
            s = s.with_struct(
                "DNFS",
                TdfStruct::new()
                    .with_i64("MDNF", mdnf)
                    .with_i64("XDNF", xdnf),
            );
        }
        if let Some(gnum) = self.find_game_num_games {
            s = s.with_struct("FGS", TdfStruct::new().with_u32("GNUM", gnum));
        }
        if let Some(dist) = self.geo_max_distance {
            s = s.with_struct("GEOS", TdfStruct::new().with_u32("DIST", dist));
        }
        if !self.generic_rule_status.is_empty() {
            s = s.with_str_struct_map(
                "GRDA",
                self.generic_rule_status.iter().map(|(k, v)| {
                    (
                        k.clone(),
                        TdfStruct::new()
                            .with_str("NAME", &v.name)
                            .with_str_list("VALU", v.matched_values.iter().cloned()),
                    )
                }),
            );
        }
        if let Some((pmin, pmax)) = self.game_size_status {
            s = s.with_struct(
                "GSRD",
                TdfStruct::new()
                    .with_u32("PMAX", pmax)
                    .with_u32("PMIN", pmin),
            );
        }
        if let Some(bval) = self.host_balance_status {
            s = s.with_struct("HBRD", TdfStruct::new().with_i64("BVAL", bval));
        }
        if let Some(vval) = self.host_viability_status {
            s = s.with_struct("HVRD", TdfStruct::new().with_i64("VVAL", vval));
        }
        if let Some(sites) = &self.ping_site_values {
            s = s.with_struct(
                "PSRS",
                TdfStruct::new().with_str_list("VALU", sites.iter().cloned()),
            );
        }
        if let Some(rval) = self.rank_rule_value {
            s = s.with_struct("RRDA", TdfStruct::new().with_u8("RVAL", rval));
        }
        if !self.skill_rule_status.is_empty() {
            s = s.with_str_struct_map(
                "SKRS",
                self.skill_rule_status.iter().map(|(k, v)| {
                    (
                        k.clone(),
                        TdfStruct::new()
                            .with_str("NAME", &v.name)
                            .with_i64("SKMN", v.min_skill_accepted)
                            .with_i64("SKMX", v.max_skill_accepted),
                    )
                }),
            );
        }
        if let Some((tmin, tmax)) = self.team_size_status {
            s = s.with_struct(
                "TSRS",
                TdfStruct::new()
                    .with_u16("TMAX", tmax)
                    .with_u16("TMIN", tmin),
            );
        }
        if !self.ued_rule_status.is_empty() {
            s = s.with_str_struct_map(
                "UEDS",
                self.ued_rule_status.iter().map(|(k, v)| {
                    (
                        k.clone(),
                        TdfStruct::new()
                            .with_i64("AMAX", v.max_accepted)
                            .with_i64("AMIN", v.min_accepted)
                            .with_i64("MUED", v.my_ued_value)
                            .with_str("NAME", &v.name),
                    )
                }),
            );
        }
        if let Some(vval) = self.virtual_game_value {
            s = s.with_struct("VGRS", TdfStruct::new().with_u8("VVAL", vval));
        }
        s
    }
}

// ============================================================================
// All 5 `Blaze::NetworkAddress` Union Builders
// ============================================================================

pub fn encode_xbox_client_network_address(xuid: u64, xddr: &[u8]) -> TdfValue {
    TdfValue::union_struct(
        NET_ADDR_XBOX_CLIENT,
        TdfStruct::new()
            .with_blob("XDDR", xddr.to_vec())
            .with_u64("XUID", xuid),
    )
}

pub fn encode_xbox_server_network_address(port: u16, site: &str, svid: u32) -> TdfValue {
    TdfValue::union_struct(
        NET_ADDR_XBOX_SERVER,
        TdfStruct::new()
            .with_u16("PORT", port)
            .with_str("SITE", site)
            .with_u32("SVID", svid),
    )
}

pub use crate::v3_common::user_sessions::{
    IpAddress as NetworkIpAddress, IpPairAddress, decode_ip_network_address,
    decode_ip_pair_network_address, encode_ip_pair_network_address_distinct,
};

pub fn encode_ip_pair_network_address(ip: Ipv4Addr, port: u16) -> TdfValue {
    IpPairAddress::symmetric(ip, port).encode_network_address()
}

pub fn encode_ip_network_address(ip: Ipv4Addr, port: u16) -> TdfValue {
    IpAddress::new(ip, port).encode_network_address()
}

pub fn encode_hostname_network_address(name: &str, port: u16) -> TdfValue {
    TdfValue::union_struct(
        NET_ADDR_HOSTNAME,
        TdfStruct::new()
            .with_str("NAME", name)
            .with_u16("PORT", port),
    )
}

// ============================================================================
// Non-ID-Parameterized `Blaze::GameManager::GameSetupReason` Union Builders
// ============================================================================

pub fn encode_dataless_setup_reason(dctx: i64) -> TdfValue {
    TdfValue::union_struct(
        SETUP_REASON_DATALESS,
        TdfStruct::new().with_i64("DCTX", dctx),
    )
}

pub fn encode_reset_dedicated_setup_reason(err: u32) -> TdfValue {
    TdfValue::union_struct(
        SETUP_REASON_RESET_DEDICATED,
        TdfStruct::new().with_u32("ERR", err),
    )
}

pub fn encode_indirect_join_setup_reason(grid: (u16, u16, i64)) -> TdfValue {
    TdfValue::union_struct(
        SETUP_REASON_INDIRECT_JOIN,
        TdfStruct::new()
            .with_object_id("GRID", grid.0, grid.1, grid.2)
            .with_i64("RPVC", 0),
    )
}

// ============================================================================
// Replicated Game, Player, and GameBrowser Wire Struct Builders
// ============================================================================

pub fn build_host_info(hpid: i64, hslt: u8) -> TdfStruct {
    TdfStruct::new()
        .with_i64("HPID", hpid)
        .with_u8("HSLT", hslt)
}

/// Complete 34-field Blaze 3.15 `GameManager::ReplicatedGameData`.
#[derive(Debug, Clone)]
pub struct ReplicatedGameData {
    pub admin_ids: Vec<i64>,
    pub attributes: BTreeMap<String, String>,
    pub public_capacity: u16,
    pub private_capacity: u16,
    pub entry_criteria: BTreeMap<String, String>,
    pub gid: u32,
    pub name: String,
    pub settings: u32,
    pub game_reporting_id: u64,
    pub state: i64,
    pub game_type: String,
    pub host_network_addresses: Vec<TdfValue>,
    pub host_session_id: u32,
    pub ignore_entry_criteria: bool,
    pub mesh_attributes: BTreeMap<String, String>,
    pub not_resetable: bool,
    pub topology: i64,
    pub persisted_game_id: String,
    pub persisted_game_secret: Vec<u8>,
    pub platform_host_id: i64,
    pub platform_host_slot: u8,
    pub presence_mode: i64,
    pub ping_site_alias: String,
    pub queue_capacity: u16,
    pub seed: u32,
    pub team_capacity: u16,
    pub topology_host_id: i64,
    pub topology_host_slot: u8,
    pub team_ids: Vec<u16>,
    pub uuid: String,
    pub voip_topology: i64,
    pub protocol_version: String,
    pub xnnc: Vec<u8>,
    pub xses: Vec<u8>,
}

impl ReplicatedGameData {
    pub fn encode_tdf(&self) -> TdfStruct {
        let nqos = TdfStruct::new()
            .with_i64("DBPS", 0)
            .with_i64("NATT", NAT_TYPE_UNKNOWN)
            .with_i64("UBPS", 0);
        let total_cap = self.public_capacity.saturating_add(self.private_capacity);
        let team_cap = if self.team_capacity > 0 {
            self.team_capacity
        } else {
            total_cap
        };
        let gpvh = if self.protocol_version.is_empty()
            || self
                .protocol_version
                .eq_ignore_ascii_case(MATCH_ANY_PROTOCOL)
        {
            0
        } else {
            dirty_net_hash(&self.protocol_version)
        };
        let admn = if self.admin_ids.is_empty() {
            vec![self.topology_host_id]
        } else {
            self.admin_ids.clone()
        };
        let tids = if self.team_ids.is_empty() {
            vec![0xFFFFu16]
        } else {
            self.team_ids.clone()
        };

        TdfStruct::new()
            .with_i64_list("ADMN", admn)
            .with_str_btree("ATTR", &self.attributes)
            .with_i64_list(
                "CAP",
                [
                    i64::from(self.public_capacity),
                    i64::from(self.private_capacity),
                ],
            )
            .with_str_btree("CRIT", &self.entry_criteria)
            .with_u32("GID", self.gid)
            .with_str("GNAM", &self.name)
            .with_u32("GPVH", gpvh)
            .with_u32("GSET", self.settings)
            .with_u64("GSID", self.game_reporting_id)
            .with_i64("GSTA", self.state)
            .with_str("GTYP", &self.game_type)
            .with_list(
                "HNET",
                WireType::Struct,
                self.host_network_addresses.clone(),
            )
            .with_u32("HSES", self.host_session_id)
            .with_bool("IGNO", self.ignore_entry_criteria)
            .with_str_btree("MATR", &self.mesh_attributes)
            .with_u16("MCAP", total_cap)
            .with_struct("NQOS", nqos)
            .with_bool("NRES", self.not_resetable)
            .with_i64("NTOP", self.topology)
            .with_str("PGID", &self.persisted_game_id)
            .with_blob("PGSR", self.persisted_game_secret.clone())
            .with_struct(
                "PHST",
                build_host_info(self.platform_host_id, self.platform_host_slot),
            )
            .with_i64("PRES", self.presence_mode)
            .with_str("PSAS", &self.ping_site_alias)
            .with_u16("QCAP", self.queue_capacity)
            .with_u32("SEED", self.seed)
            .with_u16("TCAP", team_cap)
            .with_struct(
                "THST",
                build_host_info(self.topology_host_id, self.topology_host_slot),
            )
            .with_i64_list("TIDS", tids.into_iter().map(i64::from))
            .with_str("UUID", &self.uuid)
            .with_i64("VOIP", self.voip_topology)
            .with_str("VSTR", &self.protocol_version)
            .with_blob("XNNC", self.xnnc.clone())
            .with_blob("XSES", self.xses.clone())
    }
}

/// Blaze 3.15 `GameBrowserPlayerData` (7 fields).
#[derive(Debug, Clone)]
pub struct GameBrowserPlayerData {
    pub external_id: i64,
    pub locale: u32,
    pub name: String,
    pub attributes: BTreeMap<String, String>,
    pub pid: i64,
    pub state: i64,
    pub team_index: u16,
}

impl GameBrowserPlayerData {
    pub fn encode_tdf(&self) -> TdfStruct {
        TdfStruct::new()
            .with_i64("EXID", self.external_id)
            .with_u32("LOC", self.locale)
            .with_str("NAME", &self.name)
            .with_str_btree("PATT", &self.attributes)
            .with_i64("PID", self.pid)
            .with_i64("STAT", self.state)
            .with_u16("TIDX", self.team_index)
    }
}

/// Complete 23-field Blaze 3.15 `GameBrowserGameData`.
#[derive(Debug, Clone)]
pub struct GameBrowserGameData {
    pub admin_ids: Vec<i64>,
    pub attributes: BTreeMap<String, String>,
    pub public_capacity: u16,
    pub private_capacity: u16,
    pub entry_criteria: BTreeMap<String, String>,
    pub gid: u32,
    pub name: String,
    pub settings: u32,
    pub state: i64,
    pub host_network_addresses: Vec<TdfValue>,
    pub host_blaze_id: i64,
    pub topology: i64,
    pub public_count: u16,
    pub private_count: u16,
    pub presence_mode: i64,
    pub ping_site_alias: String,
    pub persisted_game_id: String,
    pub queue_capacity: u16,
    pub queue_count: u16,
    pub roster: Vec<GameBrowserPlayerData>,
    pub team_capacity: u16,
    pub team_info: Vec<(u16, u16)>,
    pub voip_topology: i64,
    pub protocol_version: String,
}

impl GameBrowserGameData {
    pub fn encode_tdf(&self) -> TdfStruct {
        let admn = if self.admin_ids.is_empty() {
            vec![self.host_blaze_id]
        } else {
            self.admin_ids.clone()
        };
        let rost = self
            .roster
            .iter()
            .map(|p| TdfValue::Struct(p.encode_tdf()))
            .collect();
        let tinf = if self.team_info.is_empty() {
            vec![TdfValue::Struct(
                TdfStruct::new()
                    .with_u16("TID", 0xFFFF)
                    .with_u16("TSZE", self.roster.len() as u16),
            )]
        } else {
            self.team_info
                .iter()
                .map(|&(tid, tsze)| {
                    TdfValue::Struct(TdfStruct::new().with_u16("TID", tid).with_u16("TSZE", tsze))
                })
                .collect()
        };
        let team_cap = if self.team_capacity > 0 {
            self.team_capacity
        } else {
            self.public_capacity.saturating_add(self.private_capacity)
        };

        TdfStruct::new()
            .with_i64_list("ADMN", admn)
            .with_str_btree("ATTR", &self.attributes)
            .with_i64_list(
                "CAP",
                [
                    i64::from(self.public_capacity),
                    i64::from(self.private_capacity),
                ],
            )
            .with_str_btree("CRIT", &self.entry_criteria)
            .with_u32("GID", self.gid)
            .with_str("GNAM", &self.name)
            .with_u32("GSET", self.settings)
            .with_i64("GSTA", self.state)
            .with_list(
                "HNET",
                WireType::Struct,
                self.host_network_addresses.clone(),
            )
            .with_i64("HOST", self.host_blaze_id)
            .with_i64("NTOP", self.topology)
            .with_i64_list(
                "PCNT",
                [i64::from(self.public_count), i64::from(self.private_count)],
            )
            .with_i64("PRES", self.presence_mode)
            .with_str("PSAS", &self.ping_site_alias)
            .with_str("PSID", &self.persisted_game_id)
            .with_u16("QCAP", self.queue_capacity)
            .with_u16("QCNT", self.queue_count)
            .with_list("ROST", WireType::Struct, rost)
            .with_u32("SID", self.gid)
            .with_u16("TCAP", team_cap)
            .with_list("TINF", WireType::Struct, tinf)
            .with_i64("VOIP", self.voip_topology)
            .with_str("VSTR", &self.protocol_version)
    }
}

/// `Blaze::GameManager::GameBrowserMatchData` (`FIT: u32`, `GAM: GameBrowserGameData`),
/// used as each element in `NotifyGameListUpdate.UPDT`.
pub fn build_game_browser_match_data(fit_score: u32, game: TdfStruct) -> TdfStruct {
    TdfStruct::new()
        .with_u32("FIT", fit_score)
        .with_struct("GAM", game)
}

// ============================================================================
// Error & Response Builders
// ============================================================================

/// `Blaze::EntryCriteriaError` (`FCRT`).
pub fn build_entry_criteria_error(failed_criteria: &str) -> TdfStruct {
    TdfStruct::new().with_str("FCRT", failed_criteria)
}

/// `Blaze::GameManager::MatchmakingCriteriaError` (`MSG`).
pub fn build_matchmaking_criteria_error(msg: &str) -> TdfStruct {
    TdfStruct::new().with_str("MSG", msg)
}

/// `GetGameListResponse` (`GLID`, `MAXF`, `NGD`).
pub fn build_get_game_list_response(glid: u32, max_fit: u32, num_games: u32) -> TdfStruct {
    TdfStruct::new()
        .with_u32("GLID", glid)
        .with_u32("MAXF", max_fit)
        .with_u32("NGD", num_games)
}

/// `BannedListResponse` (`BANM`).
pub fn build_get_banned_list_response(banned_ids: &[i64]) -> TdfStruct {
    TdfStruct::new().with_i64_list("BANM", banned_ids.iter().copied())
}

/// Parameterized rule entry for `GetMatchmakingConfigResponse` (`4:104`).
#[derive(Debug, Clone)]
pub struct GenericRuleSummary<'a> {
    pub rule_name: &'a str,
    pub attribute_name: &'a str,
    pub attribute_type: i64,
    pub threshold_names: &'a [&'a str],
}

/// `GetMatchmakingConfigResponse` (`4:104`, `GRLS`).
pub fn build_get_matchmaking_config_response(rules: &[GenericRuleSummary<'_>]) -> TdfStruct {
    let list = rules
        .iter()
        .map(|r| {
            TdfValue::Struct(
                TdfStruct::new()
                    .with_str("ANAM", r.attribute_name)
                    .with_i64("ATYP", r.attribute_type)
                    .with_str("RNAM", r.rule_name)
                    .with_str_list("THLD", r.threshold_names.iter().copied()),
            )
        })
        .collect();
    TdfStruct::new().with_list("GRLS", WireType::Struct, list)
}

// ============================================================================
// Builders for Blaze 3.15 `GameManager` Responses & Notifications
// ============================================================================

define_gm_gid_builders!(u32, with_u32, i64, with_i64, u32, with_u32);

/// `4:20` `NotifyGameSetup` and `4:22` `NotifyJoiningPlayerInitiateConnections`.
pub fn build_notify_game_setup(
    game: TdfStruct,
    pros: Vec<TdfValue>,
    queu: Vec<TdfValue>,
    reason: TdfValue,
) -> TdfStruct {
    let mut s = TdfStruct::new()
        .with_struct("GAME", game)
        .with_list("PROS", WireType::Struct, pros)
        .with("REAS", reason);
    if !queu.is_empty() {
        s = s.with_list("QUEU", WireType::Struct, queu);
    }
    s
}

/// `4:112` `NotifyGameReset`.
pub fn build_notify_game_reset(replicated_game_data: TdfStruct) -> TdfStruct {
    TdfStruct::new().with_struct("DATA", replicated_game_data)
}

/// `4:121` `NotifyGamePlayerQueuePositionChange`.
pub fn build_notify_game_player_queue_position_change(
    gid: u32,
    pid: i64,
    queue_pos: u8,
) -> TdfStruct {
    TdfStruct::new()
        .with_u32("GID", gid)
        .with_i64("PID", pid)
        .with_u8("QID", queue_pos)
}

pub fn format_generic_rules(rules: &[GenericRulePrefs]) -> String {
    let items: Vec<String> = rules
        .iter()
        .map(|r| {
            format!(
                "{}({})=[{}]",
                r.name,
                r.threshold,
                r.desired_values.join(",")
            )
        })
        .collect();
    format!("[{}]", items.join(", "))
}

pub fn format_mesh_targets(targets: &[PlayerConnectionStatus]) -> String {
    let items: Vec<String> = targets
        .iter()
        .map(|t| match t.status {
            CONN_STATUS_DISCONNECTED => {
                format!("pid={} stat=DISCONNECTED(0) flgs=0x{:x}", t.pid, t.flags.0)
            }
            CONN_STATUS_ESTABLISHING => {
                format!("pid={} stat=ESTABLISHING(1) flgs=0x{:x}", t.pid, t.flags.0)
            }
            CONN_STATUS_CONNECTED => {
                format!("pid={} stat=CONNECTED(2) flgs=0x{:x}", t.pid, t.flags.0)
            }
            other => format!("pid={} stat={} flgs=0x{:x}", t.pid, other, t.flags.0),
        })
        .collect();
    format!("[{}]", items.join(", "))
}
