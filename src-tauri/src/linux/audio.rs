//! Linux master-output volume using PipeWire's wpctl, with PulseAudio compatibility.
use serde::Serialize;
use std::process::Command;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all="camelCase")]
pub struct AudioDevice { pub id:String, pub name:String, pub is_default:bool }
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all="camelCase")]
pub struct AudioState {
 pub available:bool, pub volume:u32, pub muted:bool,
 pub device_id:String, pub device_name:String, pub devices:Vec<AudioDevice>
}
fn run(program:&str,args:&[&str])->Result<String,String>{
 let output=Command::new(program).args(args).env("LC_ALL","C").output()
  .map_err(|e|format!("{program} is unavailable: {e}"))?;
 if !output.status.success(){return Err(format!("{program} failed: {}",String::from_utf8_lossy(&output.stderr).trim()));}
 Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
}
fn parse_wpctl_volume(output:&str)->Result<(u32,bool),String>{
 let value=output.split_whitespace().find_map(|part|part.parse::<f64>().ok())
  .ok_or_else(||format!("could not parse wpctl volume output: {output}"))?;
 Ok(((value.clamp(0.0,1.5)*100.0).round() as u32,output.contains("[MUTED]")))
}
fn parse_pactl_volume(output:&str)->Result<u32,String>{
 let percent=output.split('%').next().and_then(|left|left.rsplit_whitespace().next())
  .and_then(|value|value.parse::<u32>().ok())
  .ok_or_else(||format!("could not parse pactl sink volume: {output}"))?;
 Ok(percent.min(150))
}
fn use_wpctl()->bool { Command::new("wpctl").arg("--version").output().is_ok() }
pub fn state()->Result<AudioState,String>{
 if use_wpctl(){
  if let Ok(out)=run("wpctl",&["get-volume","@DEFAULT_AUDIO_SINK@"]){
   if let Ok((volume,muted))=parse_wpctl_volume(&out){
    return Ok(AudioState{available:true,volume,muted,device_id:"default".into(),device_name:"Default output".into(),
     devices:vec![AudioDevice{id:"default".into(),name:"Default output".into(),is_default:true}]});
   }
  }
 }
 let volume_out=run("pactl",&["get-sink-volume","@DEFAULT_SINK@"])?;
 let mute_out=run("pactl",&["get-sink-mute","@DEFAULT_SINK@"])?;
 let volume=parse_pactl_volume(&volume_out)?;
 let muted=mute_out.to_ascii_lowercase().contains("yes");
 let info=run("pactl",&["info"]).unwrap_or_default();
 let name=info.lines().find_map(|line|line.strip_prefix("Default Sink: ")).unwrap_or("Default output").to_string();
 let id=info.lines().find_map(|line|line.strip_prefix("Default Sink: ")).unwrap_or("default").to_string();
 Ok(AudioState{available:true,volume,muted,device_id:id.clone(),device_name:name.clone(),
  devices:vec![AudioDevice{id,name,is_default:true}]})
}
pub fn set_volume(volume:u32)->Result<AudioState,String>{
 let value=volume.min(100);
 if use_wpctl(){
  if run("wpctl",&["set-volume","@DEFAULT_AUDIO_SINK@",&format!("{:.2}",value as f64/100.0)]).is_err(){
   run("pactl",&["set-sink-volume","@DEFAULT_SINK@",&format!("{value}%")])?;
  }
 }else{run("pactl",&["set-sink-volume","@DEFAULT_SINK@",&format!("{value}%")])?;}
 state()
}
pub fn set_mute(muted:Option<bool>)->Result<AudioState,String>{
 let current=state()?;
 let target=muted.unwrap_or(!current.muted);
 if use_wpctl(){
  if run("wpctl",&["set-mute","@DEFAULT_AUDIO_SINK@",if target{"1"}else{"0"}]).is_err(){
   run("pactl",&["set-sink-mute","@DEFAULT_SINK@",if target{"1"}else{"0"}])?;
  }
 }else{run("pactl",&["set-sink-mute","@DEFAULT_SINK@",if target{"1"}else{"0"}])?;}
 state()
}
pub fn step(delta:i32)->Result<AudioState,String>{
 let current=state()?;
 set_volume((current.volume as i32+delta).clamp(0,100) as u32)
}
pub fn set_device(id:&str)->Result<AudioState,String>{
 let current=state()?;
 if id==current.device_id || id=="default"{return Ok(current);}
 Err("Linux audio device switching is not implemented yet; use the Cinnamon sound settings to choose an output.".into())
}
#[cfg(test)] mod tests{
 use super::*;
 #[test] fn parses_pipewire_volume_and_mute(){assert_eq!(parse_wpctl_volume("Volume: 0.65 [MUTED]").unwrap(),(65,true));}
 #[test] fn parses_pulse_volume(){assert_eq!(parse_pactl_volume("Volume: front-left: 65536 / 100% / 0.00 dB").unwrap(),100);}
 #[test] fn clamps_high_pipewire_volume(){assert_eq!(parse_wpctl_volume("Volume: 1.20").unwrap().0,120);}
}