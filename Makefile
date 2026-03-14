update-ambiances:
	cp ambients/*.json web/public/ambients/
	cp ambients/*.json Soma26-iOS/Soma26/
	cp ambients/*.json Soma26-iOS/Soma26\ macOS/
	cp -r sounds/* Soma26-iOS/Soma26/sounds/
	cp -r sounds/* Soma26-iOS/Soma26\ macOS/sounds/
	cp -r sounds/* web/public/sounds/

build-wasm: update-ambiances
	cd web && npm run build:wasm

build-xcframework:
	./build_xcframework.sh
	./install_ios_lib.sh Soma26-iOS/

add-arch:
	rustup target add aarch64-apple-darwin
	rustup target add aarch64-apple-ios
	rustup target add aarch64-apple-ios-sim

deploy-web: build-wasm
	cd web && npx vercel build --prod && npx vercel deploy --prod --yes

build-expo-android:
	./expo-app/build_android_expo.sh

run-expo-android: build-expo-android
	cd expo-app && npx expo run:android

prebuild-expo-android: 
	cd expo-app && npx expo prebuild --platform android

.PHONY: update-ambiances build-xcframework deploy-web build-deploy-web build-expo-android run-expo-android