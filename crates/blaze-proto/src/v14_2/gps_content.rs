//! Blaze 14.2 `GpsContentController` (`0x001B`) command IDs.

pub const COMP_GPS_CONTENT_CONTROLLER: u16 = 0x001b;

pub const CMD_FILE_PETITION: u16 = 1;
pub const CMD_FETCH_CONTENT: u16 = 2;
pub const CMD_SHOW_CONTENT: u16 = 3;

/// All 3 standard Blaze 14.2 `GpsContentController` (`0x001B`) RPC command IDs.
pub const ALL_GPS_COMMANDS: [u16; 3] = [CMD_FILE_PETITION, CMD_FETCH_CONTENT, CMD_SHOW_CONTENT];

pub fn gps_command_name(id: u16) -> &'static str {
    match id {
        CMD_FILE_PETITION => "filePetition",
        CMD_FETCH_CONTENT => "fetchContent",
        CMD_SHOW_CONTENT => "showContent",
        _ => "unknownGpsContentControllerCommand",
    }
}
