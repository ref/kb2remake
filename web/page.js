// What the page does for the game, see `src/web.rs`. Loaded after the script of
// macroquad, whose `canvas`, `animation`, `wasm_memory` and `miniquad_add_plugin` it uses.
"use strict";

(function () {
    // Other games on the same address have their own names.
    const PREFIX = "kb2remake/";
    let answer = new Uint8Array(0);
    let leftFullscreen = false;
    let unsaved = false;

    // What the player reads while there is no picture.
    const note = document.getElementById("note");
    const words = /^ru\b/i.test(navigator.language || "") ? {
        loading: "Игра загружается...",
        noGraphics: "Игре нужен WebGL, а этот браузер его не даёт. Попробуйте другой браузер или включите аппаратное ускорение в настройках.",
        noStart: "Игра не запустилась. Обновите страницу или попробуйте другой браузер.",
        stopped: "В игре произошла ошибка, и она остановилась. Обновите страницу, чтобы продолжить с последней записи.",
    } : {
        loading: "The game is loading...",
        noGraphics: "The game needs WebGL, and this browser does not offer it. Try another browser or turn on hardware acceleration in the settings.",
        noStart: "The game did not start. Reload the page or try another browser.",
        stopped: "The game has met an error and stopped. Reload the page to go on from the last save.",
    };
    let failed = false;

    // The first trouble is the cause, the others follow from it.
    function fail(message) {
        if (failed) return;
        failed = true;
        note.textContent = message;
        note.hidden = false;
    }
    note.textContent = words.loading;

    const text = (at, length) => new TextDecoder().decode(new Uint8Array(wasm_memory.buffer, at, length));

    function keep(words) {
        answer = new TextEncoder().encode(words);
        return answer.length;
    }

    // A file is the time of its writing, a new line and the text. The storage throws
    // when it is full or forbidden.
    function read(key) {
        const kept = localStorage.getItem(key);
        if (kept === null) return null;
        const end = kept.indexOf("\n");
        return { time: Number(kept.slice(0, end)) || 0, text: kept.slice(end + 1) };
    }

    // The browser would smooth edges, which costs much on a large screen and does nothing
    // for whole pixels. Without alpha the page does not shine through the picture.
    const getContext = canvas.getContext.bind(canvas);
    canvas.getContext = (kind, options) => {
        const context = getContext(kind, { antialias: false, alpha: false, ...options });
        if (!context) fail(words.noGraphics);
        return context;
    };

    // Whatever keeps the game from starting, macroquad only writes it to the console.
    let started = false;
    const logError = console.error;
    console.error = (...what) => {
        logError.apply(console, what);
        if (!started && /^WASM|Error/.test(String(what[0]))) fail(words.noStart);
    };

    // The clock of the game is the time of the frame as the browser gives it. The one of
    // macroquad counts whole milliseconds at the end of a frame, so things move unevenly.
    // Old browsers do not tell when the page was opened.
    const opened = performance.timeOrigin || Date.now() - performance.now();
    let frameTime = performance.now();
    const drawFrame = animation;
    animation = (time) => {
        frameTime = Math.max(frameTime, time);
        try {
            drawFrame();
        } catch (error) {
            // No other frame will come.
            unsaved = false;
            fail(words.stopped);
            throw error;
        }
        if (!started) {
            started = true;
            failed = false;
            note.hidden = true;
        }
    };

    const calls = {
        now: () => (opened + frameTime) / 1000,
        web_write(file, fileLength, from, length) {
            try {
                localStorage.setItem(PREFIX + text(file, fileLength), Date.now() + "\n" + text(from, length));
                return 1;
            } catch (error) {
                console.error(error);
                return 0;
            }
        },
        web_read(file, length) {
            try {
                const found = read(PREFIX + text(file, length));
                return found ? keep(found.text) : -1;
            } catch (error) {
                console.error(error);
                return -1;
            }
        },
        web_files() {
            try {
                const keys = Object.keys(localStorage).filter((key) => key.startsWith(PREFIX));
                const files = keys.map((key) => ({ name: key.slice(PREFIX.length), time: read(key).time }));
                files.sort((a, b) => b.time - a.time);
                return keep(files.map((file) => file.name).join("\n"));
            } catch (error) {
                console.error(error);
                return -1;
            }
        },
        web_language: () => keep(navigator.language || ""),
        web_take(to) {
            new Uint8Array(wasm_memory.buffer, to, answer.length).set(answer);
        },
        web_left_fullscreen() {
            const left = leftFullscreen;
            leftFullscreen = false;
            return left ? 1 : 0;
        },
        web_unsaved(yes) {
            unsaved = yes === 1;
        },
    };

    // Not every browser can fill the screen, and an error here would stop the game.
    function setFullscreen(on) {
        try {
            const done = on ? canvas.requestFullscreen() : document.fullscreenElement && document.exitFullscreen();
            // A refusal also comes as the event "fullscreenerror".
            if (done) done.catch(() => {});
        } catch (error) {
            leftFullscreen = true;
        }
    }

    // The picture for "Continue" is copied from the screen. Without alpha the screen may
    // not be copied straight into a texture that has it, so its pixels are read first.
    function copyScreen(target, level, format, x, y, width, height, border) {
        const pixels = new Uint8Array(width * height * 4);
        gl.readPixels(x, y, width, height, gl.RGBA, gl.UNSIGNED_BYTE, pixels);
        gl.texImage2D(target, level, format, width, height, border, format, gl.UNSIGNED_BYTE, pixels);
    }

    function register_plugin(imports) {
        Object.assign(imports.env, calls, { sapp_set_fullscreen: setFullscreen, glCopyTexImage2D: copyScreen });
        // A sound is decoded in the background. One made just before it is played would
        // stay silent, so it waits for a moment.
        const { audio_play_buffer: play, audio_source_is_loaded: ready } = imports.env;
        imports.env.audio_play_buffer = function (sound, volume, repeat) {
            if (ready(sound)) return play(sound, volume, repeat);
            let tries = 20;
            const later = setInterval(() => {
                if (ready(sound)) play(sound, volume, repeat);
                if (ready(sound) || --tries === 0) clearInterval(later);
            }, 10);
            return 0;
        };
    }
    miniquad_add_plugin({ register_plugin, version: 1, name: "kb2remake_page" });

    document.addEventListener("fullscreenchange", () => {
        leftFullscreen = !document.fullscreenElement;
    });
    document.addEventListener("fullscreenerror", () => (leftFullscreen = true));
    // The browser asks whether to leave, in words of its own.
    window.addEventListener("beforeunload", (event) => {
        if (!unsaved) return;
        event.preventDefault();
        event.returnValue = "";
    });
    // The right button belongs to the game, and F11 fills the screen through it.
    canvas.addEventListener("contextmenu", (event) => event.preventDefault());
    canvas.addEventListener("keydown", (event) => {
        if (event.code === "F11") event.preventDefault();
    });
})();
