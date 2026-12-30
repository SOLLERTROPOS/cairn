package com.cairn.app

/** JNI bindings to `libcairn_core.so`. */
object NativeCore {
    val isAvailable: Boolean = try {
        System.loadLibrary("cairn_core")
        true
    } catch (_: UnsatisfiedLinkError) {
        false
    }

    /** Lists a directory. Throws `java.io.IOException` on failure. */
    @JvmStatic
    external fun listDir(path: String): Array<FileEntry>?

    /** Recursively finds entries under [root] whose names contain [query]. */
    @JvmStatic
    external fun search(root: String, query: String, limit: Int): Array<FileEntry>?
}
