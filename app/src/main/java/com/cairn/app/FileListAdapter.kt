package com.cairn.app

import android.content.Context
import android.content.res.ColorStateList
import android.view.LayoutInflater
import android.view.View
import android.view.ViewGroup
import android.widget.BaseAdapter
import android.widget.ImageView
import android.widget.TextView
import java.time.Instant
import java.time.ZoneId
import java.util.Locale

/** Row adapter for the single-pane directory list. */
class FileListAdapter(private val context: Context) : BaseAdapter() {
    private val inflater = LayoutInflater.from(context)
    private var entries: List<FileEntry> = emptyList()

    fun submit(newEntries: List<FileEntry>) {
        entries = newEntries
        notifyDataSetChanged()
    }

    override fun getCount(): Int = entries.size

    override fun getItem(position: Int): FileEntry = entries[position]

    override fun getItemId(position: Int): Long = position.toLong()

    override fun getView(position: Int, convertView: View?, parent: ViewGroup): View {
        val view: View
        val holder: ViewHolder
        if (convertView == null) {
            view = inflater.inflate(R.layout.item_entry, parent, false)
            holder = ViewHolder(
                icon = view.findViewById(R.id.entry_icon),
                name = view.findViewById(R.id.entry_name),
                meta = view.findViewById(R.id.entry_meta),
            )
            view.tag = holder
        } else {
            view = convertView
            holder = view.tag as ViewHolder
        }
        bind(holder, entries[position])
        return view
    }

    private fun bind(holder: ViewHolder, entry: FileEntry) {
        val iconRes = if (entry.isDir) R.drawable.ic_folder else R.drawable.ic_file
        val iconColor = context.getColor(if (entry.isDir) R.color.accent else R.color.text_secondary)
        holder.icon.setImageResource(iconRes)
        holder.icon.imageTintList = ColorStateList.valueOf(iconColor)
        holder.name.text = entry.name
        holder.meta.text = describe(entry)
    }

    private fun describe(entry: FileEntry): String {
        val date = formatDate(entry.modified)
        val separator = context.getString(R.string.meta_separator)
        return if (entry.isDir) {
            val label = context.getString(R.string.meta_folder)
            if (date != null) "$label$separator$date" else label
        } else {
            val size = formatSize(entry.size)
            if (date != null) "$size$separator$date" else size
        }
    }

    private fun formatDate(millis: Long): String? {
        if (millis <= 0L) return null
        return Instant.ofEpochMilli(millis).atZone(ZoneId.systemDefault()).toLocalDate().toString()
    }

    private fun formatSize(bytes: Long): String {
        if (bytes < 1024L) return "$bytes B"
        val units = arrayOf("KB", "MB", "GB", "TB")
        var value = bytes.toDouble() / 1024.0
        var unit = 0
        while (value >= 1024.0 && unit < units.lastIndex) {
            value /= 1024.0
            unit++
        }
        return String.format(Locale.US, "%.1f %s", value, units[unit])
    }

    private class ViewHolder(
        val icon: ImageView,
        val name: TextView,
        val meta: TextView,
    )
}
