package com.cairn.app

/**
 * One filesystem entry. Instantiated from Rust (`core/src/jni_bridge.rs`) with
 * the constructor signature `(String, String, boolean, long, long)`.
 *
 * [modified] is milliseconds since the Unix epoch, or 0 when unknown.
 */
data class FileEntry(
    val name: String,
    val path: String,
    val isDir: Boolean,
    val size: Long,
    val modified: Long,
)
