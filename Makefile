update-ambiances:
	cp ambients/*.json web/public/ambients/
	cp ambients/*.json Soma26-iOS/Soma26/

build-wasm: update-ambiances
	cd web && npm run build:wasm

.PHONY: update-ambiances