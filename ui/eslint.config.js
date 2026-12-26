// ESLint flat 설정. 프론트 품질 게이트 정본: .cursor/rules/quality-verification.mdc 1절.
import js from "@eslint/js";
import tseslint from "typescript-eslint";
import solid from "eslint-plugin-solid";

const recommended = solid.configs["flat/recommended"];

export default tseslint.config(
  { ignores: ["dist/**", "node_modules/**"] },
  js.configs.recommended,
  ...tseslint.configs.recommended,
  recommended,
  {
    files: ["**/*.tsx"],
    settings: {
      "solid/reactivity": true,
    },
    rules: {
      // 정본 props를 JSX 밖에서 디스트럭처링하는 패턴을 허용한다(사용자 결정 2026-12-24).
      "solid/reactivity": "off",
    },
  },
);