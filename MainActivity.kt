package com.chessoffline.app

import android.app.Activity
import android.os.Bundle
import android.graphics.Color
import android.graphics.Typeface
import android.view.Gravity
import android.widget.Button
import android.widget.GridLayout
import android.widget.LinearLayout
import android.widget.TextView
import android.widget.Toast

class MainActivity : Activity() {
    private val board = arrayOf(
        charArrayOf('♜','♞','♝','♛','♚','♝','♞','♜'),
        charArrayOf('♟','♟','♟','♟','♟','♟','♟','♟'),
        charArrayOf(' ',' ',' ',' ',' ',' ',' ',' '),
        charArrayOf(' ',' ',' ',' ',' ',' ',' ',' '),
        charArrayOf(' ',' ',' ',' ',' ',' ',' ',' '),
        charArrayOf(' ',' ',' ',' ',' ',' ',' ',' '),
        charArrayOf('♙','♙','♙','♙','♙','♙','♙','♙'),
        charArrayOf('♖','♘','♗','♕','♔','♗','♘','♖')
    )
    private var selected = -1
    private var level = "Любитель"
    private lateinit var boardGrid: GridLayout
    private lateinit var status: TextView
    private lateinit var history: TextView

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        render()
    }

    private fun dp(v: Int): Int = (v * resources.displayMetrics.density).toInt()

    private fun render() {
        val page = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            setPadding(dp(16), dp(18), dp(16), dp(12))
            setBackgroundColor(Color.rgb(17, 24, 39))
        }
        val header = TextView(this).apply {
            text = "CHESS OFFLINE"
            textSize = 23f
            setTextColor(Color.WHITE)
            typeface = Typeface.DEFAULT_BOLD
            gravity = Gravity.CENTER
        }
        page.addView(header, LinearLayout.LayoutParams(-1, dp(42)))
        val subtitle = TextView(this).apply {
            text = "Шахматы с тренером · офлайн"
            textSize = 13f
            setTextColor(Color.rgb(174, 187, 205))
            gravity = Gravity.CENTER
        }
        page.addView(subtitle, LinearLayout.LayoutParams(-1, dp(28)))

        status = TextView(this).apply {
            text = "Выбери уровень и начни партию"
            textSize = 14f
            setTextColor(Color.WHITE)
            gravity = Gravity.CENTER
            setPadding(0, dp(10), 0, dp(10))
        }
        page.addView(status)

        boardGrid = GridLayout(this).apply {
            rowCount = 8
            columnCount = 8
            setBackgroundColor(Color.rgb(31, 41, 55))
            setPadding(dp(2), dp(2), dp(2), dp(2))
        }
        val boardSize = (resources.displayMetrics.widthPixels - dp(36)).coerceAtLeast(dp(280))
        val cell = boardSize / 8
        for (r in 0..7) for (c in 0..7) {
            val index = r * 8 + c
            val b = Button(this).apply {
                text = board[r][c].toString()
                textSize = 29f
                setTextColor(if (r < 2) Color.rgb(25, 30, 38) else Color.WHITE)
                setPadding(0, 0, 0, 0)
                minWidth = 0; minimumWidth = 0
                minHeight = 0; minimumHeight = 0
                isAllCaps = false
                setBackgroundColor(if (index == selected) Color.rgb(246, 210, 80) else if ((r+c)%2==0) Color.rgb(238, 238, 210) else Color.rgb(118, 150, 86))
                setOnClickListener { onSquare(index) }
            }
            boardGrid.addView(b, GridLayout.LayoutParams().apply {
                width = cell; height = cell
                rowSpec = GridLayout.spec(r); columnSpec = GridLayout.spec(c)
            })
        }
        page.addView(boardGrid, LinearLayout.LayoutParams(boardSize, boardSize).apply {
            gravity = Gravity.CENTER
            topMargin = dp(12)
        })

        val levelRow = LinearLayout(this).apply { gravity = Gravity.CENTER; orientation = LinearLayout.HORIZONTAL }
        listOf("Новичок", "Любитель", "Опытный", "Сильный").forEach { name ->
            val b = Button(this).apply {
                text = name
                textSize = 10f
                isAllCaps = false
                setOnClickListener {
                    level = name
                    status.text = "Уровень тренера: $level"
                    Toast.makeText(this@MainActivity, "Выбран уровень: $level", Toast.LENGTH_SHORT).show()
                }
            }
            levelRow.addView(b, LinearLayout.LayoutParams(0, dp(46), 1f).apply {
                marginStart = dp(2); marginEnd = dp(2)
            })
        }
        page.addView(levelRow)

        val actions = LinearLayout(this).apply { gravity = Gravity.CENTER; orientation = LinearLayout.HORIZONTAL }
        actions.addView(actionButton("Новая партия") {
            selected = -1
            status.text = "Новая партия · тренер: $level"
            Toast.makeText(this@MainActivity, "Демо-оболочка: игровой движок ещё не подключён", Toast.LENGTH_LONG).show()
            render()
        }, LinearLayout.LayoutParams(0, dp(48), 1f))
        actions.addView(actionButton("Отмена") {
            selected = -1
            render()
        }, LinearLayout.LayoutParams(0, dp(48), 1f))
        page.addView(actions)

        history = TextView(this).apply {
            text = "ХОДЫ\nПока ходов нет"
            textSize = 13f
            setTextColor(Color.rgb(200, 210, 225))
            setPadding(dp(8), dp(10), dp(8), 0)
        }
        page.addView(history)
        setContentView(page)
    }

    private fun actionButton(label: String, action: () -> Unit) = Button(this).apply {
        text = label; isAllCaps = false; setOnClickListener { action() }
    }

    private fun onSquare(index: Int) {
        val r = index / 8
        val c = index % 8
        if (selected == -1) {
            if (board[r][c] != ' ') selected = index
        } else {
            val sr = selected / 8
            val sc = selected % 8
            if (selected != index && board[r][c] == ' ') {
                board[r][c] = board[sr][sc]
                board[sr][sc] = ' '
                status.text = "Выбрано: ${'a' + sc}${8-sr} → ${'a' + c}${8-r} · демонстрация интерфейса"
            }
            selected = -1
        }
        render()
    }
}
