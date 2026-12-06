const agent = typeof navigator === "undefined" ? "" : navigator.userAgent;
export const IS_LINUX = /\bLinux\b/i.test(agent) && !/Android/i.test(agent);
export const IS_WINDOWS = /Windows/i.test(agent);
