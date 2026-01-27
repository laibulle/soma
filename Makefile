update-ambiances:
	cp *.json web/public/ambiances/
	cp *.json Soma26-iOS/Soma26/

build-wasm:
	cd web && npm run build:wasm

.PHONY: update-ambiances