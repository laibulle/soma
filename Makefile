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

build-kmp-web:
	cd Soma26 && ./gradlew wasmJsBrowserDistribution

deploy-kmp-web:
	cd Soma26/composeApp/build/dist/wasmJs/productionExecutable && npx vercel deploy --prod --yes --name soma

build-deploy-kmp-web: build-kmp-web deploy-kmp-web

.PHONY: update-ambiances build-xcframework deploy-kmp-web build-deploy-kmp-web