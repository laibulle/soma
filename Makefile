update-ambiances:
	cp ambients/*.json web/public/ambients/
	cp ambients/*.json Soma26-iOS/Soma26\ macOS/
	cp ambients/*.json expo-app/assets/ambients/
	cp ambients/*.json expo-app/public/ambients/
	cp -r sounds/* Soma26-iOS/Soma26\ macOS/sounds/
	cp -r sounds/* web/public/sounds/
	cp -r sounds/* expo-app/public/sounds/

build-wasm: update-ambiances
	cd web && npm run build:wasm

build-xcframework:
	./build_xcframework.sh
	./install_ios_lib.sh Soma26-iOS/

render-focus:
	cargo run --release -p soma-cli -- render ambients/focus.json --output target/soma-focus.wav --duration 30 --volume 0.5

render-brown-noise:
	cargo run --release -p soma-cli -- render-noise --kind brown --output target/soma-brown-noise.wav --duration 30 --volume 0.5 --seed 26

render-focus-pulse:
	cargo run --release -p soma-cli -- render-pulse --kind brown --frequency 16 --depth 0.14 --floor 0.90 --shape 2.2 --fade-in 5 --output target/soma-focus-pulse.wav --duration 30 --volume 0.5 --seed 26

render-focus-texture:
	cargo run --release -p soma-cli -- render-focus-texture --output target/soma-focus-texture.wav --duration 30 --volume 0.5 --seed 26

play-focus-texture:
	cargo run --release -p soma-cli -- play-focus-texture --volume 0.35 --seed 26

predict-harmony:
	cargo run --release -p soma-cli -- predict-harmony --history I,Iadd9,vi --steps 12 --seed 26

add-arch:
	rustup target add aarch64-apple-darwin
	rustup target add aarch64-apple-ios
	rustup target add aarch64-apple-ios-sim

# deploy-web: build-wasm
# 	cd web && npx vercel build --prod && npx vercel deploy --prod --yes

build-expo-android:
	./expo-app/build_android_expo.sh

run-expo-android: build-expo-android
	cd expo-app && npx expo run:android

prebuild-expo-android: 
	cd expo-app && npx expo prebuild --platform android

build-expo-web: update-ambiances
	wasm-pack build wasm --target web --out-dir ../expo-app/soma-wasm-pkg
	sed -i '' "s|new URL('soma_wasm_bg.wasm', import.meta.url)|'/soma_wasm_bg.wasm'|" expo-app/soma-wasm-pkg/soma_wasm.js
	cp expo-app/soma-wasm-pkg/soma_wasm_bg.wasm expo-app/public/soma_wasm_bg.wasm
	cd expo-app && npx expo export --platform web
	cp -r expo-app/.vercel expo-app/dist/
	rm -r expo-app/dist/.vercel/output/

build-android-release: build-expo-android
	cd expo-app/android && ./gradlew app:bundleRelease

deploy-expo-web: build-expo-web
	cd expo-app/dist && npx vercel build --prod && npx vercel deploy --prebuilt --prod --yes

.PHONY: update-ambiances build-xcframework render-focus render-brown-noise render-focus-pulse render-focus-texture play-focus-texture predict-harmony deploy-web build-deploy-web build-expo-android run-expo-android build-expo-web deploy-expo-web
