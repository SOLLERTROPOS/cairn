//! JNI entry points consumed by `com.cairn.app.NativeCore` on Android.

use std::path::Path;
use std::time::UNIX_EPOCH;

use jni::objects::{JClass, JObject, JString, JValue};
use jni::sys::{jint, jobjectArray};
use jni::JNIEnv;

use crate::{list_dir, FilenameIndex};

const ENTRY_CLASS: &str = "com/cairn/app/FileEntry";
const ENTRY_CTOR: &str = "(Ljava/lang/String;Ljava/lang/String;ZJJ)V";

fn java_long(millis: u128) -> i64 {
    i64::try_from(millis).unwrap_or(i64::MAX)
}

fn entries_to_java<'local>(
    env: &mut JNIEnv<'local>,
    entries: &[crate::Entry],
) -> jni::errors::Result<jobjectArray> {
    let class = env.find_class(ENTRY_CLASS)?;
    let array = env.new_object_array(entries.len() as i32, &class, JObject::null())?;

    for (index, entry) in entries.iter().enumerate() {
        let name = env.new_string(&entry.name)?;
        let path = env.new_string(entry.path.to_string_lossy())?;
        let modified = entry
            .modified
            .and_then(|time| time.duration_since(UNIX_EPOCH).ok())
            .map(|duration| java_long(duration.as_millis()))
            .unwrap_or(0);

        let object = env.new_object(
            &class,
            ENTRY_CTOR,
            &[
                JValue::Object(&name),
                JValue::Object(&path),
                JValue::Bool(u8::from(entry.is_dir)),
                JValue::Long(entry.size as i64),
                JValue::Long(modified),
            ],
        )?;
        env.set_object_array_element(&array, index as i32, &object)?;
    }

    Ok(array.into_raw())
}

fn throw_io(env: &mut JNIEnv, message: &str) -> jobjectArray {
    let _ = env.throw_new("java/io/IOException", message);
    std::ptr::null_mut()
}

/// `listDir(path: String): Array<FileEntry>?`
#[no_mangle]
#[allow(non_snake_case)]
pub extern "system" fn Java_com_cairn_app_NativeCore_listDir<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    path: JString<'local>,
) -> jobjectArray {
    let result = (|| -> Result<jobjectArray, String> {
        let path: String = env.get_string(&path).map_err(|e| e.to_string())?.into();
        let entries = list_dir(Path::new(&path)).map_err(|e| e.to_string())?;
        entries_to_java(&mut env, &entries).map_err(|e| e.to_string())
    })();

    match result {
        Ok(array) => array,
        Err(message) => throw_io(&mut env, &message),
    }
}

/// `search(root: String, query: String, limit: Int): Array<FileEntry>?`
#[no_mangle]
#[allow(non_snake_case)]
pub extern "system" fn Java_com_cairn_app_NativeCore_search<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    root: JString<'local>,
    query: JString<'local>,
    limit: jint,
) -> jobjectArray {
    let result = (|| -> Result<jobjectArray, String> {
        let root: String = env.get_string(&root).map_err(|e| e.to_string())?.into();
        let query: String = env.get_string(&query).map_err(|e| e.to_string())?.into();
        let index = FilenameIndex::build(Path::new(&root)).map_err(|e| e.to_string())?;
        let limit = if limit < 0 { 0 } else { limit as usize };
        let matches: Vec<crate::Entry> = index
            .search_limited(&query, limit)
            .into_iter()
            .cloned()
            .collect();
        entries_to_java(&mut env, &matches).map_err(|e| e.to_string())
    })();

    match result {
        Ok(array) => array,
        Err(message) => throw_io(&mut env, &message),
    }
}
