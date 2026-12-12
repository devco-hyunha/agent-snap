//! `execute` 브리지의 JS 값과 JSON 값 변환. 재귀 변환 한곳 정본.
//!
//! 함수·프미스·순환 참조는 JSON으로 못 바꾸므로 없음으로 돌려줌.

use rquickjs::Array;
use rquickjs::Ctx;
use rquickjs::Filter;
use rquickjs::Object;
use rquickjs::String;
use rquickjs::Value;
use rquickjs::atom::Atom;

use serde_json::Map;
use serde_json::Value as Json;

/// 순환 참조 깊이를 막는 상한. 이 넘기면 없음.
const MAX_DEPTH: usize = 8;

/// JS 값을 JSON 값으로 바꿈. 순환 참조·함수·프미스는 없음.
pub fn to_json<'js>(ctx: &Ctx<'js>, value: &Value<'js>) -> Option<Json> {
    json_of(ctx, value, 0)
}

/// 깊이를 세며 JS 값을 JSON 값으로 바꿈.
fn json_of<'js>(ctx: &Ctx<'js>, value: &Value<'js>, depth: usize) -> Option<Json> {
    if depth > MAX_DEPTH {
        return None;
    }
    if value.is_string() {
        let text = value.as_string()?.to_string().ok()?;
        return Some(Json::String(text));
    }
    if value.is_bool() {
        return value.as_bool().map(Json::Bool);
    }
    if value.is_number() {
        return value.as_number().map(Json::from);
    }
    if value.is_null() || value.is_undefined() {
        return Some(Json::Null);
    }
    if value.is_array() {
        return array_of(ctx, value, depth).map(Json::Array);
    }
    if value.is_object() {
        return object_of(ctx, value, depth).map(Json::Object);
    }
    None
}

/// JS 배열을 JSON 배열로 바꿈.
fn array_of<'js>(ctx: &Ctx<'js>, value: &Value<'js>, depth: usize) -> Option<Vec<Json>> {
    let array = value.as_array()?;
    let mut items = Vec::new();
    for index in 0..array.len() {
        let item = array.get::<Value<'js>>(index).ok()?;
        items.push(json_of(ctx, &item, depth + 1)?);
    }
    Some(items)
}

/// JS 객체를 JSON 객체로 바꿈. 열거 가능한 고유 키만 씀.
fn object_of<'js>(
    ctx: &Ctx<'js>,
    value: &Value<'js>,
    depth: usize,
) -> Option<Map<std::string::String, Json>> {
    let object = value.as_object()?;
    let mut entries = Map::new();
    for key in object.own_keys::<Atom<'js>>(Filter::default()) {
        let atom = key.ok()?;
        let name = atom.to_string().ok()?;
        let item = object.get::<_, Value<'js>>(name.as_str()).ok()?;
        entries.insert(name, json_of(ctx, &item, depth + 1)?);
    }
    Some(entries)
}

/// JSON 값을 JS 값으로 바꿈. JS로 옮길 수 없으면 없음.
// 지금은 JS→JSON 방향만 쓰지만 양방향 변환 정본으로 두므로 살려 둠.
#[allow(dead_code)]
pub(crate) fn from_json<'js>(ctx: &Ctx<'js>, value: &Json) -> Option<Value<'js>> {
    match value {
        Json::Null => Some(Value::new_null(ctx.clone())),
        Json::Bool(flag) => Some(Value::new_bool(ctx.clone(), *flag)),
        Json::Number(number) => number
            .as_f64()
            .map(|number| Value::new_number(ctx.clone(), number)),
        Json::String(text) => Some(String::from_str(ctx.clone(), text).ok()?.into_value()),
        Json::Array(items) => {
            let array = Array::new(ctx.clone()).ok()?;
            for (index, item) in items.iter().enumerate() {
                array.set(index, from_json(ctx, item)?).ok()?;
            }
            Some(array.into_value())
        }
        Json::Object(entries) => {
            let object = Object::new(ctx.clone()).ok()?;
            for (key, item) in entries {
                object.set(key.as_str(), from_json(ctx, item)?).ok()?;
            }
            Some(object.into_value())
        }
    }
}
