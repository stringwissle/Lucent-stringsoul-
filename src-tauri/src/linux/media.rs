//! MPRIS media control via playerctl (D-Bus session-bus client).
//! playerctl speaks the standard org.mpris.MediaPlayer2 protocol; no Windows SMTC APIs are used.
use serde::Serialize;
use std::process::Command;

#[derive(Debug,Clone,Serialize)]
#[serde(rename_all="camelCase")]
pub struct MediaState{
 pub available:bool,pub title:String,pub artist:String,pub album:String,
 pub status:String,pub source_app:String,pub is_liner:bool,pub thumbnail:Option<String>,
 pub can_next:bool,pub can_previous:bool,pub duration_ms:u64,pub position_ms:u64,
 pub position_at:i64,pub can_seek:bool
}
impl Default for MediaState{
 fn default()->Self{Self{available:false,title:String::new(),artist:String::new(),album:String::new(),status:String::new(),
 source_app:String::new(),is_liner:false,thumbnail:None,can_next:false,can_previous:false,duration_ms:0,
 position_ms:0,position_at:0,can_seek:false}}
}
fn run(player:Option<&str>,args:&[&str])->Result<String,String>{
 let mut command=Command::new("playerctl");
 if let Some(player)=player{command.arg("--player").arg(player);}
 let output=command.args(args).env("LC_ALL","C").output()
  .map_err(|e|format!("MPRIS support requires playerctl (D-Bus media controller): {e}"))?;
 if !output.status.success(){return Err(String::from_utf8_lossy(&output.stderr).trim().to_string());}
 Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
}
fn field(player:&str,format:&str)->String{
 run(Some(player),&["metadata","--format",format]).unwrap_or_default()
}
fn truth(value:&str)->bool{
 value.split(|ch:char| !ch.is_ascii_alphabetic())
  .any(|part| part.eq_ignore_ascii_case("true") || part=="1" || part.eq_ignore_ascii_case("yes"))
}
/// MPRIS capabilities are D-Bus properties, not entries in the metadata dictionary.
fn player_property_bool(player:&str,property:&str)->bool{
 let service=if player.starts_with("org.mpris.MediaPlayer2."){player.to_string()}
  else{format!("org.mpris.MediaPlayer2.{player}")};
 let output=Command::new("gdbus")
  .args(["call","--session","--dest",&service,"--object-path","/org/mpris/MediaPlayer2",
   "--method","org.freedesktop.DBus.Properties.Get","org.mpris.MediaPlayer2.Player",property])
  .env("LC_ALL","C").output();
 output.ok().filter(|result|result.status.success())
  .map(|result|truth(&String::from_utf8_lossy(&result.stdout))).unwrap_or(false)
}
fn status_value(value:&str)->&'static str{match value.trim(){"Playing"=>"Playing","Paused"=>"Paused","Stopped"=>"Stopped",_=>"Unknown"}}
fn active_player()->Result<String,String>{
 let players=run(None,&["-l"])?;
 let names=players.lines().map(str::trim).filter(|name|!name.is_empty()).collect::<Vec<_>>();
 names.iter().find(|name|run(Some(name),&["status"]).map(|s|s=="Playing").unwrap_or(false))
  .or_else(||names.first()).map(|name|(*name).to_string()).ok_or_else(||"no MPRIS media player is available".into())
}
pub fn state()->MediaState{
 let player=match active_player(){Ok(value)=>value,Err(_)=>return MediaState::default()};
 let player=player.as_str();
 let status=run(Some(player),&["status"]).unwrap_or_default();
 let title=field(player,"{{title}}");
 let artist=field(player,"{{artist}}");
 let album=field(player,"{{album}}");
 let art=field(player,"{{mpris:artUrl}}");
 let duration_us=field(player,"{{mpris:length}}").parse::<u64>().unwrap_or(0);
 let position_seconds=run(Some(player),&["position"]).ok().and_then(|s|s.parse::<f64>().ok()).unwrap_or(0.0);
 let duration_ms=duration_us/1000;
 let position_ms=(position_seconds.max(0.0)*1000.0).round() as u64;
 let can_next=player_property_bool(player,"CanGoNext");
 let can_previous=player_property_bool(player,"CanGoPrevious");
 let can_seek=player_property_bool(player,"CanSeek");
 MediaState{available:true,title,artist,album,status:status_value(&status).into(),source_app:player.to_string(),
 is_liner:player.to_ascii_lowercase().contains("liner"),thumbnail:if art.starts_with("https://")||art.starts_with("http://"){Some(art)}else{None},
 can_next,can_previous,duration_ms,position_ms,position_at:chrono::Utc::now().timestamp_millis(),can_seek}
}
pub fn command(action:&str)->Result<(),String>{
 let args:&[&str]=match action{"toggle"=>&["play-pause"],"pause"=>&["pause"],"play"=>&["play"],"next"=>&["next"],"previous"=>&["previous"],
 _=>return Err(format!("unknown media action '{action}'"))};
 let player=active_player()?;
 run(Some(&player),args).map(|_|())
}
pub fn seek(position_ms:i64)->Result<(),String>{
 let player=active_player()?;
 run(Some(&player),&["position",&format!("{:.3}",position_ms.max(0) as f64/1000.0)]).map(|_|())
}
#[cfg(test)]mod tests{use super::*;#[test]fn maps_mpris_status(){assert_eq!(status_value("Playing"),"Playing");assert_eq!(status_value("Paused"),"Paused");assert_eq!(status_value("bogus"),"Unknown");}
#[test]fn parses_boolean_capabilities(){assert!(truth("true"));assert!(truth("(true,)"));assert!(!truth("false"));assert!(!truth("(false,)"));}}