const {
  withProjectBuildGradle,
  withAppBuildGradle,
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

  return config;
}

module.exports = withSomaNative;
