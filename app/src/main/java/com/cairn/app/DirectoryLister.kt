package com.cairn.app

import java.io.File
import java.io.IOException

/**
 * Lists directories through the Rust core when the native library is present,
 * and falls back to Kotlin's [File] API otherwise.
 */
object DirectoryLister {
    fun list(path: String): List<FileEntry> {
        if (NativeCore.isAvailable) {
            return NativeCore.listDir(path)?.toList()
                ?: throw IOException("Native listing returned no result for $path")
        }
        return listWithKotlin(File(path))
    }

    private fun listWithKotlin(dir: File): List<FileEntry> {
        val children = dir.listFiles() ?: throw IOException("Cannot read $dir")
        return children
            .map { file ->
                val isDir = file.isDirectory
                FileEntry(
                    name = file.name,
                    path = file.absolutePath,
                    isDir = isDir,
                    size = if (isDir) 0L else file.length(),
                    modified = file.lastModified(),
                )
            }
            .sortedWith(
                compareByDescending<FileEntry> { it.isDir }
                    .thenBy { it.name.lowercase() }
                    .thenBy { it.name },
            )
    }
}
