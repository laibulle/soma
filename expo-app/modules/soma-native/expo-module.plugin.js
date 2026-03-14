const {
  withProjectBuildGradle,
  withAppBuildGradle,
  withAndroidManifest,
} = require("expo/config-plugins");

function withSomaNative(config) {
  // Add jniLibs source set to app-level build.gradle
  config = withAppBuildGradle(config, (config) => {
    if (!config.modResults.contents.includes("jniLibs.srcDirs")) {
      config.modResults.contents = config.modResults.contents.replace(
        /android\s*{/,
        `android {
    sourceSets {
        main {
            jniLibs.srcDirs += ["\${project.rootDir}/../modules/soma-native/android/jniLibs"]
        }
    }`,
      );
    }
    return config;
  });

  // Add network permissions needed for Cast HTTP server
  config = withAndroidManifest(config, (config) => {
    const manifest = config.modResults.manifest;
    const permissions = manifest["uses-permission"] || [];

    const addPerm = (name) => {
      if (!permissions.find((p) => p.$?.["android:name"] === name)) {
        permissions.push({ $: { "android:name": name } });
      }
    };
    addPerm("android.permission.ACCESS_WIFI_STATE");
    addPerm("android.permission.ACCESS_NETWORK_STATE");

    manifest["uses-permission"] = permissions;
    return config;
  });

  return config;
}

module.exports = withSomaNative;
