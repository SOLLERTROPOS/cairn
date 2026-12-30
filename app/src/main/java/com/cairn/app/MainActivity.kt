package com.cairn.app

import android.app.Activity
import android.os.Bundle
import android.os.Environment
import android.view.View
import android.widget.ListView
import android.widget.TextView
import android.widget.Toast
import java.io.File

/** Single-pane file browser: path bar, directory list, and bottom action bar. */
class MainActivity : Activity() {
    private lateinit var pathBar: TextView
    private lateinit var listView: ListView
    private lateinit var adapter: FileListAdapter
    private var currentPath: String = "/"

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        setContentView(R.layout.activity_main)

        pathBar = findViewById(R.id.path_bar)
        listView = findViewById(R.id.file_list)
        adapter = FileListAdapter(this)
        listView.adapter = adapter
        listView.emptyView = findViewById(R.id.empty_view)

        listView.setOnItemClickListener { _, _, position, _ ->
            val entry = adapter.getItem(position)
            if (entry.isDir) openDirectory(entry.path)
        }

        bindStubAction(R.id.action_search, R.string.action_search)
        bindStubAction(R.id.action_new, R.string.action_new)
        bindStubAction(R.id.action_sort, R.string.action_sort)
        bindStubAction(R.id.action_more, R.string.action_more)

        val restoredPath = savedInstanceState?.getString(STATE_PATH)
        if (restoredPath != null) {
            openDirectory(restoredPath)
        } else {
            openInitialDirectory()
        }
    }

    override fun onSaveInstanceState(outState: Bundle) {
        super.onSaveInstanceState(outState)
        outState.putString(STATE_PATH, currentPath)
    }

    @Suppress("DEPRECATION", "OVERRIDE_DEPRECATION")
    override fun onBackPressed() {
        if (currentPath != "/") {
            val parent = File(currentPath).parent
            if (parent != null && openDirectory(parent)) return
        }
        super.onBackPressed()
    }

    private fun openInitialDirectory() {
        val external = Environment.getExternalStorageDirectory()?.absolutePath
        if (external != null && openDirectory(external, showErrors = false)) return
        openDirectory("/")
    }

    private fun openDirectory(path: String, showErrors: Boolean = true): Boolean {
        val listing = try {
            DirectoryLister.list(path)
        } catch (e: Exception) {
            if (showErrors) {
                val message = getString(R.string.error_listing, e.message ?: path)
                Toast.makeText(this, message, Toast.LENGTH_SHORT).show()
            }
            return false
        }
        currentPath = path
        pathBar.text = path
        adapter.submit(listing)
        listView.setSelection(0)
        return true
    }

    private fun bindStubAction(viewId: Int, labelRes: Int) {
        findViewById<View>(viewId).setOnClickListener {
            val message = getString(R.string.stub_toast, getString(labelRes))
            Toast.makeText(this, message, Toast.LENGTH_SHORT).show()
        }
    }

    private companion object {
        const val STATE_PATH = "current_path"
    }
}
