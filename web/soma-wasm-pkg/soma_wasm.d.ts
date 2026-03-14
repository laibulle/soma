/* tslint:disable */
/* eslint-disable */

export class SomaPlayer {
    free(): void;
    [Symbol.dispose](): void;
    constructor();
    /**
     * Play a scene provided as a JSON string.
     * Optionally accepts atmosphere audio data (mp3 bytes) to bypass file loading.
     * Volume is a float between 0.0 and 1.0.
     */
    play_scene_json(json_data: string, atmosphere_data?: Uint8Array | null, volume?: number | null): void;
    stop(): void;
}

export function init_panic_hook(): void;

export type InitInput = RequestInfo | URL | Response | BufferSource | WebAssembly.Module;

export interface InitOutput {
    readonly memory: WebAssembly.Memory;
    readonly __wbg_somaplayer_free: (a: number, b: number) => void;
    readonly somaplayer_new: () => number;
    readonly somaplayer_play_scene_json: (a: number, b: number, c: number, d: number, e: number, f: number) => [number, number];
    readonly somaplayer_stop: (a: number) => void;
    readonly init_panic_hook: () => void;
    readonly wasm_bindgen__closure__destroy__h9a5cc62208fedc8b: (a: number, b: number) => void;
    readonly wasm_bindgen__convert__closures_____invoke__h2b06dac2caff721a: (a: number, b: number) => void;
    readonly __wbindgen_malloc: (a: number, b: number) => number;
    readonly __wbindgen_realloc: (a: number, b: number, c: number, d: number) => number;
    readonly __wbindgen_exn_store: (a: number) => void;
    readonly __externref_table_alloc: () => number;
    readonly __wbindgen_externrefs: WebAssembly.Table;
    readonly __wbindgen_free: (a: number, b: number, c: number) => void;
    readonly __externref_table_dealloc: (a: number) => void;
    readonly __wbindgen_start: () => void;
}

export type SyncInitInput = BufferSource | WebAssembly.Module;

/**
 * Instantiates the given `module`, which can either be bytes or
 * a precompiled `WebAssembly.Module`.
 *
 * @param {{ module: SyncInitInput }} module - Passing `SyncInitInput` directly is deprecated.
 *
 * @returns {InitOutput}
 */
export function initSync(module: { module: SyncInitInput } | SyncInitInput): InitOutput;

/**
 * If `module_or_path` is {RequestInfo} or {URL}, makes a request and
 * for everything else, calls `WebAssembly.instantiate` directly.
 *
 * @param {{ module_or_path: InitInput | Promise<InitInput> }} module_or_path - Passing `InitInput` directly is deprecated.
 *
 * @returns {Promise<InitOutput>}
 */
export default function __wbg_init (module_or_path?: { module_or_path: InitInput | Promise<InitInput> } | InitInput | Promise<InitInput>): Promise<InitOutput>;
