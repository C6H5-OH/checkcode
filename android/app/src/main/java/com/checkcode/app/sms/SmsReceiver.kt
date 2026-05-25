package com.checkcode.app.sms

import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.provider.Telephony
import android.util.Log

class SmsReceiver : BroadcastReceiver() {

    override fun onReceive(context: Context, intent: Intent) {
        if (intent.action != Telephony.Sms.Intents.SMS_RECEIVED_ACTION) return

        val messages = Telephony.Sms.Intents.getMessagesFromIntent(intent) ?: return

        for (sms in messages) {
            val sender = sms.displayOriginatingAddress ?: continue
            val body = sms.messageBody ?: continue

            val result = CodeExtractor.extract(body) ?: continue

            Log.d("SmsReceiver", "Code extracted: ${result.code} from $sender (confidence=${result.confidence})")

            // Forward to relay service
            val serviceIntent = Intent(context, SmsMonitorService::class.java).apply {
                action = SmsMonitorService.ACTION_CODE_RECEIVED
                putExtra(SmsMonitorService.EXTRA_CODE, result.code)
                putExtra(SmsMonitorService.EXTRA_SENDER, sender)
                putExtra(SmsMonitorService.EXTRA_BODY, body)
            }
            context.startService(serviceIntent)
        }
    }
}
