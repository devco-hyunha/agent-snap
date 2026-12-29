// 진입점(루트 요소 탐색 및 앱 뷰 마운트)
import { render } from "@solidjs/web";
import { createLayoutStore } from "./state/layout/layout.ts";
import { App } from "./app";
import { getLocale } from "./constants/locale";
import { initAppearance } from "./state/settings/theme.ts";
import "./assets/styles/styles.css";

initAppearance();
const root = document.getElementById("root");
if (root === null) throw new Error(getLocale().ERR_NO_ROOT);

render(() => <App store={createLayoutStore()} />, root);
