update-ambiances:
	cp ambients/*.json web/public/ambients/
	cp ambients/*.json Soma26-iOS/Soma26/
	cp -r sounds/* web/public/sounds/

build-wasm: update-ambiances
	cd web && npm run build:wasm

build-xcframework:
	./build_xcframework.sh

.PHONY: update-ambiances build-xcframework