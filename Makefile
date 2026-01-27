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
	./install_xcframework.sh Soma26-iOS/

.PHONY: update-ambiances build-xcframework