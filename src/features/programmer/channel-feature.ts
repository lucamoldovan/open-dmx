import type { Channel, FeatureTab } from "../../types";

export function channelFeature(channel: Channel): Exclude<FeatureTab, "ALL"> {
  const label = [channel.name, ...channel.logical_channels.map((logical) => logical.attribute)].join(" ").toLowerCase();
  if (/dimmer|intensity|shutter/.test(label)) return "DIMMER";
  if (/colour|color|rgb|cyan|magenta|yellow|amber|white|uv|hue|saturation/.test(label)) return "COLOR";
  if (/pan|tilt|position|rotation/.test(label)) return "POSITION";
  if (/gobo|wheel|pattern/.test(label)) return "GOBO";
  if (/beam|prism|iris|zoom|frost|focus|edge|blade/.test(label)) return /focus/.test(label) ? "FOCUS" : "BEAM";
  if (/focus/.test(label)) return "FOCUS";
  return "OTHER";
}
