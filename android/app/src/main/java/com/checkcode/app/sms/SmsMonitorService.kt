package com.checkcode.app.sms

import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.Service
import android.content.Intent
import android.os.IBinder
import android.util.Log
import com.checkcode.app.relay.RelayClient

class SmsMonitorService : Service() {

    companion object {
        const val ACTION_CODE_RECEIVED = "com.checkcode.app.CODE_RECEIVED"
        const val EXTRA_CODE = "code"
        const val EXTRA_SENDER = "sender"
        const val EXTRA_BODY = "body"
        private const val CHANNEL_ID = "sms_monitor"
        private const val NOTIFICATION_ID = 1
    }

    private val relayClient = RelayClient()

    override fun onCreate() {
        super.onCreate()
        createNotificationChannel()
        val notification = buildNotification("Monitoring SMS for verification codes")
        startForeground(NOTIFICATION_ID, notification)
        relayClient.connect()
        Log.d("SmsMonitorService", "Service started, relay connected")
    }

    override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
        if (intent?.action == ACTION_CODE_RECEIVED) {
            val code = intent.getStringExtra(EXTRA_CODE) ?: return START_STICKY
            val sender = intent.getStringExtra(EXTRA_SENDER) ?: ""
            val body = intent.getStringExtra(EXTRA_BODY) ?: ""

            Log.d("SmsMonitorService", "Sending code: $code from $sender")
            relayClient.sendCode(code, sender, body)

            // Update notification
            val notification = buildNotification("Last code: $code (from $sender)")
            val nm = getSystemService(NotificationManager::class.java)
            nm.notify(NOTIFICATION_ID, notification)
        }
        return START_STICKY
    }

    override fun onBind(intent: Intent?): IBinder? = null

    override fun onDestroy() {
        super.onDestroy()
        relayClient.disconnect()
    }

    private fun createNotificationChannel() {
        val channel = NotificationChannel(
            CHANNEL_ID,
            "SMS Monitor",
            NotificationManager.IMPORTANCE_LOW
        ).apply {
            description = "Keeps SMS monitoring active"
        }
        val nm = getSystemService(NotificationManager::class.java)
        nm.createNotificationChannel(channel)
    }

    private fun buildNotification(text: String): Notification {
        return Notification.Builder(this, CHANNEL_ID)
            .setContentTitle("CheckCode")
            .setContentText(text)
            .setSmallIcon(android.R.drawable.ic_dialog_info)
            .setOngoing(true)
            .build()
    }
}
