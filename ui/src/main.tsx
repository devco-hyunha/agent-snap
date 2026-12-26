// 진입점. 루트 요소를 찾고 앱 뷰를 마운트한다.
import { render } from "@solidjs/web";
import { createLayoutStore } from "./state/layout/layout.ts";
import { App } from "./app";
import { getLocale } from "./constants/locale";
import "./assets/styles/styles.css";

const root = document.getElementById("root");
if (root === null) throw new Error(getLocale().ERR_NO_ROOT);

render(() => <App store={createLayoutStore()} />, root);
