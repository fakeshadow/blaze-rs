//! Blaze SDK 2.11 (`Fire1` framing + fixed-width big-endian Heat2 TLV) protocol constants,
//! request parsers, and TDF serializers.
//!
//! All definitions in this module are title-neutral EA Blaze 2.11 primitives. Identical
//! component/command/notification/error IDs, PS3 `SceNpId` helpers, and wire-compatible TDF
//! structs are shared directly with [`crate::v3_9`] / [`crate::v3_15`] (via `v3_common`) while
//! layering Blaze 2.x fixed-width Heat2 codecs and Blaze 2.11 schema deltas (`GameReporting`
//! `0x000C`, 32-bit `BUID`/`ENID`/`EID`/`USID`, fixed-width `STIM`, 4-field `PreAuthResponse`,
//! attribute-map `SubmitGameReportRequest`, etc.).

pub mod auth;
pub mod gamereporting;
pub mod redirector;
pub mod stats;
pub mod user_sessions;
pub mod util;

use bytes::Bytes;

pub use crate::heat2::Tag;
pub use crate::heat2_v2::{
    Heat2Reader, Heat2Struct, Heat2V2Error, Heat2Value, MAX_HEAT2_COLLECTION_LEN, MAX_HEAT2_DEPTH,
    TdfMessage, UNION_ACTIVE_NONE, WireType, decode_tdf_root, encode_tdf_root, write_varint,
};

/// Framing dialect used by Blaze SDK 2.11 (`Fire1` 12-byte base header + jumbo options).
pub type Blaze211 = crate::Fire1Dialect;

/// Standard EA Blaze 2.11 component IDs.
pub mod component {
    pub use crate::v3_common::component::{AUTHENTICATION, REDIRECTOR, STATS, USER_SESSIONS, UTIL};

    /// Blaze 2.x `GameReporting` component ID (`0x000C`; reassigned to `0x001C` in Blaze 3.x).
    pub const GAME_REPORTING: u16 = 0x000C;
}

/// Standard EA Blaze 2.11 16-bit Fire1 system error codes and 32-bit SDK expansion helper.
pub mod error {
    pub use crate::v3_common::error::{
        BLAZE_ERR_AUTHENTICATION_REQUIRED, BLAZE_ERR_AUTHORIZATION_REQUIRED,
        BLAZE_ERR_COMMAND_NOT_FOUND, BLAZE_ERR_COMPONENT_NOT_FOUND, BLAZE_ERR_DISCONNECTED,
        BLAZE_ERR_DUPLICATE_LOGIN, BLAZE_ERR_OK, BLAZE_ERR_SYSTEM, BLAZE_ERR_TIMEOUT,
        expand_sdk_error,
    };
}

/// Standard Blaze 2.11 packed 24-bit TDF member tags (reusing [`crate::heat2::Tag`]).
pub mod tags {
    use crate::heat2::{TAG_VALU, Tag};

    // Common & Union
    pub const VALU: Tag = TAG_VALU;

    // Redirector (0x0005)
    pub const ADDR: Tag = Tag::from_str_const("ADDR");
    pub const AMAP: Tag = Tag::from_str_const("AMAP");
    pub const BSDK: Tag = Tag::from_str_const("BSDK");
    pub const BTIM: Tag = Tag::from_str_const("BTIM");
    pub const CLNT: Tag = Tag::from_str_const("CLNT");
    pub const CSKU: Tag = Tag::from_str_const("CSKU");
    pub const CVER: Tag = Tag::from_str_const("CVER");
    pub const DPRT: Tag = Tag::from_str_const("DPRT");
    pub const DSDK: Tag = Tag::from_str_const("DSDK");
    pub const ENV: Tag = Tag::from_str_const("ENV");
    pub const FPID: Tag = Tag::from_str_const("FPID");
    pub const GTAG: Tag = Tag::from_str_const("GTAG");
    pub const HOST: Tag = Tag::from_str_const("HOST");
    pub const IP: Tag = Tag::from_str_const("IP");
    pub const LOC: Tag = Tag::from_str_const("LOC");
    pub const MASK: Tag = Tag::from_str_const("MASK");
    pub const MSGS: Tag = Tag::from_str_const("MSGS");
    pub const NAME: Tag = Tag::from_str_const("NAME");
    pub const NMAP: Tag = Tag::from_str_const("NMAP");
    pub const PLAT: Tag = Tag::from_str_const("PLAT");
    pub const PORT: Tag = Tag::from_str_const("PORT");
    pub const PROF: Tag = Tag::from_str_const("PROF");
    pub const SECU: Tag = Tag::from_str_const("SECU");
    pub const SID: Tag = Tag::from_str_const("SID");
    pub const SIP: Tag = Tag::from_str_const("SIP");
    pub const SITE: Tag = Tag::from_str_const("SITE");
    pub const SPRT: Tag = Tag::from_str_const("SPRT");
    pub const XDNS: Tag = Tag::from_str_const("XDNS");
    pub const XUID: Tag = Tag::from_str_const("XUID");

    // Util (0x0009)
    pub const ADRS: Tag = Tag::from_str_const("ADRS");
    pub const ANON: Tag = Tag::from_str_const("ANON");
    pub const BWPS: Tag = Tag::from_str_const("BWPS");
    pub const CDAT: Tag = Tag::from_str_const("CDAT");
    pub const CFID: Tag = Tag::from_str_const("CFID");
    pub const CIDS: Tag = Tag::from_str_const("CIDS");
    pub const CINF: Tag = Tag::from_str_const("CINF");
    pub const CMAC: Tag = Tag::from_str_const("CMAC");
    pub const CONF: Tag = Tag::from_str_const("CONF");
    pub const DATA: Tag = Tag::from_str_const("DATA");
    pub const DISA: Tag = Tag::from_str_const("DISA");
    pub const FCCR: Tag = Tag::from_str_const("FCCR");
    pub const FILT: Tag = Tag::from_str_const("FILT");
    pub const KEY: Tag = Tag::from_str_const("KEY");
    pub const LANG: Tag = Tag::from_str_const("LANG");
    pub const LNP: Tag = Tag::from_str_const("LNP");
    pub const LTPS: Tag = Tag::from_str_const("LTPS");
    pub const MAC: Tag = Tag::from_str_const("MAC");
    pub const NOOK: Tag = Tag::from_str_const("NOOK");
    pub const PSA: Tag = Tag::from_str_const("PSA");
    pub const PSP: Tag = Tag::from_str_const("PSP");
    pub const QOSS: Tag = Tag::from_str_const("QOSS");
    pub const SDLY: Tag = Tag::from_str_const("SDLY");
    pub const SKEY: Tag = Tag::from_str_const("SKEY");
    pub const SMAP: Tag = Tag::from_str_const("SMAP");
    pub const SNA: Tag = Tag::from_str_const("SNA");
    pub const SPCT: Tag = Tag::from_str_const("SPCT");
    pub const STIM: Tag = Tag::from_str_const("STIM");
    pub const SVER: Tag = Tag::from_str_const("SVER");
    pub const SVID: Tag = Tag::from_str_const("SVID");
    pub const TELE: Tag = Tag::from_str_const("TELE");
    pub const TICK: Tag = Tag::from_str_const("TICK");
    pub const TYPE: Tag = Tag::from_str_const("TYPE");

    // Authentication (0x0001)
    pub const AGUP: Tag = Tag::from_str_const("AGUP");
    pub const BUID: Tag = Tag::from_str_const("BUID");
    pub const DSNM: Tag = Tag::from_str_const("DSNM");
    pub const FRST: Tag = Tag::from_str_const("FRST");
    pub const LAST: Tag = Tag::from_str_const("LAST");
    pub const LLOG: Tag = Tag::from_str_const("LLOG");
    pub const MAIL: Tag = Tag::from_str_const("MAIL");
    pub const PCTK: Tag = Tag::from_str_const("PCTK");
    pub const PDTL: Tag = Tag::from_str_const("PDTL");
    pub const PID: Tag = Tag::from_str_const("PID");
    pub const PRIV: Tag = Tag::from_str_const("PRIV");
    pub const SESS: Tag = Tag::from_str_const("SESS");
    pub const SPAM: Tag = Tag::from_str_const("SPAM");
    pub const TCKT: Tag = Tag::from_str_const("TCKT");
    pub const THST: Tag = Tag::from_str_const("THST");
    pub const TURI: Tag = Tag::from_str_const("TURI");
    pub const UID: Tag = Tag::from_str_const("UID");
    pub const XREF: Tag = Tag::from_str_const("XREF");
    pub const XTYP: Tag = Tag::from_str_const("XTYP");

    // UserSessions (0x7802)
    pub const AID: Tag = Tag::from_str_const("AID");
    pub const ALOC: Tag = Tag::from_str_const("ALOC");
    pub const BPS: Tag = Tag::from_str_const("BPS");
    pub const CMAP: Tag = Tag::from_str_const("CMAP");
    pub const CTY: Tag = Tag::from_str_const("CTY");
    pub const DBPS: Tag = Tag::from_str_const("DBPS");
    pub const DMAP: Tag = Tag::from_str_const("DMAP");
    pub const EDAT: Tag = Tag::from_str_const("EDAT");
    pub const EXBB: Tag = Tag::from_str_const("EXBB");
    pub const EXID: Tag = Tag::from_str_const("EXID");
    pub const EXIP: Tag = Tag::from_str_const("EXIP");
    pub const FLGS: Tag = Tag::from_str_const("FLGS");
    pub const HWFG: Tag = Tag::from_str_const("HWFG");
    pub const ID: Tag = Tag::from_str_const("ID");
    pub const INIP: Tag = Tag::from_str_const("INIP");
    pub const LTYP: Tag = Tag::from_str_const("LTYP");
    pub const NATT: Tag = Tag::from_str_const("NATT");
    pub const NLMP: Tag = Tag::from_str_const("NLMP");
    pub const NQOS: Tag = Tag::from_str_const("NQOS");
    pub const ONLN: Tag = Tag::from_str_const("ONLN");
    pub const PSLM: Tag = Tag::from_str_const("PSLM");
    pub const QDAT: Tag = Tag::from_str_const("QDAT");
    pub const UATT: Tag = Tag::from_str_const("UATT");
    pub const UBPS: Tag = Tag::from_str_const("UBPS");
    pub const ULST: Tag = Tag::from_str_const("ULST");
    pub const USER: Tag = Tag::from_str_const("USER");
    pub const USID: Tag = Tag::from_str_const("USID");

    // Stats (0x0007)
    pub const AGGR: Tag = Tag::from_str_const("AGGR");
    pub const ANAM: Tag = Tag::from_str_const("ANAM");
    pub const BNAM: Tag = Tag::from_str_const("BNAM");
    pub const CENT: Tag = Tag::from_str_const("CENT");
    pub const CID: Tag = Tag::from_str_const("CID");
    pub const CNT: Tag = Tag::from_str_const("CNT");
    pub const COUN: Tag = Tag::from_str_const("COUN");
    pub const CTYP: Tag = Tag::from_str_const("CTYP");
    pub const DESC: Tag = Tag::from_str_const("DESC");
    pub const EID: Tag = Tag::from_str_const("EID");
    pub const ENAM: Tag = Tag::from_str_const("ENAM");
    pub const ENID: Tag = Tag::from_str_const("ENID");
    pub const ETYP: Tag = Tag::from_str_const("ETYP");
    pub const FRMT: Tag = Tag::from_str_const("FRMT");
    pub const GRNM: Tag = Tag::from_str_const("GRNM");
    pub const GRPS: Tag = Tag::from_str_const("GRPS");
    pub const IDLS: Tag = Tag::from_str_const("IDLS");
    pub const KIND: Tag = Tag::from_str_const("KIND");
    pub const KSIT: Tag = Tag::from_str_const("KSIT");
    pub const KSUM: Tag = Tag::from_str_const("KSUM");
    pub const KSVL: Tag = Tag::from_str_const("KSVL");
    pub const LBID: Tag = Tag::from_str_const("LBID");
    pub const LBSZ: Tag = Tag::from_str_const("LBSZ");
    pub const LDLS: Tag = Tag::from_str_const("LDLS");
    pub const LDSC: Tag = Tag::from_str_const("LDSC");
    pub const LIST: Tag = Tag::from_str_const("LIST");
    pub const META: Tag = Tag::from_str_const("META");
    pub const PCTR: Tag = Tag::from_str_const("PCTR");
    pub const POFF: Tag = Tag::from_str_const("POFF");
    pub const PTYP: Tag = Tag::from_str_const("PTYP");
    pub const RANK: Tag = Tag::from_str_const("RANK");
    pub const RSTA: Tag = Tag::from_str_const("RSTA");
    pub const SDSC: Tag = Tag::from_str_const("SDSC");
    pub const SNAM: Tag = Tag::from_str_const("SNAM");
    pub const STAT: Tag = Tag::from_str_const("STAT");
    pub const STRT: Tag = Tag::from_str_const("STRT");
    pub const STS: Tag = Tag::from_str_const("STS");
    pub const TIME: Tag = Tag::from_str_const("TIME");
    pub const VID: Tag = Tag::from_str_const("VID");

    // GameReporting (0x000C)
    pub const ATRB: Tag = Tag::from_str_const("ATRB");
    pub const EROR: Tag = Tag::from_str_const("EROR");
    pub const FNL: Tag = Tag::from_str_const("FNL");
    pub const FNSH: Tag = Tag::from_str_const("FNSH");
    pub const GRID: Tag = Tag::from_str_const("GRID");
    pub const GTYP: Tag = Tag::from_str_const("GTYP");
    pub const PRCS: Tag = Tag::from_str_const("PRCS");
    pub const RPMP: Tag = Tag::from_str_const("RPMP");
    pub const RPRT: Tag = Tag::from_str_const("RPRT");
    pub const RTM: Tag = Tag::from_str_const("RTM");
}

/// Encode a Blaze 2.11 root [`Heat2Struct`], returning empty [`Bytes`] if encoding exceeds limits.
pub fn encode_tdf(body: &Heat2Struct) -> Bytes {
    encode_tdf_root(body).unwrap_or_default()
}

/// Decode a Blaze 2.11 top-level fixed-width Heat2 TDF payload directly into a [`Heat2Struct`].
///
/// An empty payload returns an empty [`Heat2Struct`].
pub fn decode_tdf(bytes: &[u8]) -> Result<Heat2Struct, Heat2V2Error> {
    if bytes.is_empty() {
        return Ok(Heat2Struct::new());
    }
    decode_tdf_root(bytes)
}
