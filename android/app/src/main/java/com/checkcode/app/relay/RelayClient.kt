package com.checkcode.app.relay

import android.util.Log
import com.google.gson.Gson
import okhttp3.*
import okio.ByteString
import java.util.concurrent.TimeUnit

class RelayClient {

    private val gson = Gson()
    private var webSocket: WebSocket? = null
    private var deviceId: String = ""
    private var pairedDeviceId: String? = null
    private val client = OkHttpClient.Builder()
        .readTimeout(0, TimeUnit.MILLISECONDS)
        .pingInterval(30, TimeUnit.SECONDS)
        .build()

    fun connect(serverUrl: String = "ws://10.0.2.2:8080") {
        val request = Request.Builder().url(serverUrl).build()
        webSocket = client.newWebSocket(request, object : WebSocketListener() {
            override fun onOpen(webSocket: WebSocket, response: Response) {
                Log.d("RelayClient", "Connected to relay")
                // Register this device
                val register = mapOf(
                    "type" to "register",
                    "device_id" to deviceId,
                    "device_type" to "android"
                )
                webSocket.send(gson.toJson(register))
            }

            override fun onMessage(webSocket: WebSocket, text: String) {
                handleMessage(text)
            }

            override fun onClosing(webSocket: WebSocket, code: Int, reason: String) {
                webSocket.close(1000, null)
            }

            override fun onFailure(webSocket: WebSocket, t: Throwable, response: Response?) {
                Log.e("RelayClient", "Connection failed: ${t.message}")
                // TODO: exponential backoff reconnect
            }
        })
    }

    fun sendCode(code: String, sender: String, body: String) {
        val target = pairedDeviceId ?: run {
            Log.w("RelayClient", "Not paired, cannot send code")
            return
        }

        // MVP: send plaintext. Phase 2 will encrypt with AES-256-GCM
        val payload = gson.toJson(mapOf(
            "code" to code,
            "sender" to sender,
            "timestamp" to System.currentTimeMillis()
        ))

        val message = mapOf(
            "type" to "code",
            "target_device" to target,
            "encrypted_payload" to payload  // MVP: not actually encrypted yet
        )
        webSocket?.send(gson.toJson(message))
        Log.d("RelayClient", "Code sent to $target")
    }

    fun pair(pairingCode: String) {
        val message = mapOf(
            "type" to "pair",
            "pairing_code" to pairingCode
        )
        webSocket?.send(gson.toJson(message))
    }

    fun disconnect() {
        webSocket?.close(1000, "App closed")
    }

    private fun handleMessage(text: String) {
        try {
            val msg = gson.fromJson(text, Map::class.java) as Map<String, Any>
            when (msg["type"]) {
                "registered" -> {
                    deviceId = msg["device_id"] as? String ?: ""
                    Log.d("RelayClient", "Registered as $deviceId")
                }
                "paired" -> {
                    pairedDeviceId = msg["partner_device"] as? String
                    Log.d("RelayClient", "Paired with $pairedDeviceId")
                }
                "pong" -> { /* heartbeat response */ }
                "error" -> {
                    Log.e("RelayClient", "Server error: ${msg["message"]}")
                }
            }
        } catch (e: Exception) {
            Log.e("RelayClient", "Failed to parse message: ${e.message}")
        }
    }
}
