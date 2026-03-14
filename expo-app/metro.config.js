const { getDefaultConfig } = require("expo/metro-config");

const config = getDefaultConfig(__dirname);

// Serve .wasm files as assets
config.resolver.assetExts.push("wasm");

module.exports = config;
