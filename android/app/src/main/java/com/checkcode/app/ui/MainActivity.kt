package com.checkcode.app.ui

import android.Manifest
import android.content.Intent
import android.content.pm.PackageManager
import android.os.Build
import android.os.Bundle
import android.widget.Toast
import androidx.activity.ComponentActivity
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.compose.setContent
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.unit.dp
import androidx.core.content.ContextCompat
import com.checkcode.app.sms.SmsMonitorService

class MainActivity : ComponentActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        setContent {
            MaterialTheme {
                MainScreen()
            }
        }
    }

    @Composable
    private fun MainScreen() {
        val context = LocalContext.current
        var pairingCode by remember { mutableStateOf("") }
        var serverUrl by remember { mutableStateOf("ws://10.0.2.2:8080") }
        var isMonitoring by remember { mutableStateOf(false) }

        val permissionLauncher = rememberLauncherForActivityResult(
            ActivityResultContracts.RequestMultiplePermissions()
        ) { permissions ->
            val allGranted = permissions.all { it.value }
            if (allGranted) {
                startMonitoring(context, serverUrl)
                isMonitoring = true
            } else {
                Toast.makeText(context, "SMS permissions required", Toast.LENGTH_LONG).show()
            }
        }

        Surface(
            modifier = Modifier.fillMaxSize(),
            color = MaterialTheme.colorScheme.background
        ) {
            Column(
                modifier = Modifier.padding(24.dp),
                verticalArrangement = Arrangement.spacedBy(16.dp),
                horizontalAlignment = Alignment.CenterHorizontally
            ) {
                Text(
                    text = "CheckCode",
                    style = MaterialTheme.typography.headlineLarge
                )

                Text(
                    text = "SMS Verification Code Relay",
                    style = MaterialTheme.typography.bodyLarge,
                    color = MaterialTheme.colorScheme.onSurfaceVariant
                )

                OutlinedTextField(
                    value = serverUrl,
                    onValueChange = { serverUrl = it },
                    label = { Text("Server URL") },
                    modifier = Modifier.fillMaxWidth(),
                    singleLine = true
                )

                OutlinedTextField(
                    value = pairingCode,
                    onValueChange = { pairingCode = it },
                    label = { Text("Pairing Code") },
                    keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Number),
                    modifier = Modifier.fillMaxWidth(),
                    singleLine = true
                )

                Button(
                    onClick = {
                        // TODO: relayClient.pair(pairingCode)
                        Toast.makeText(context, "Pairing: $pairingCode", Toast.LENGTH_SHORT).show()
                    },
                    modifier = Modifier.fillMaxWidth(),
                    enabled = pairingCode.length >= 4
                ) {
                    Text("Pair with Desktop")
                }

                Spacer(modifier = Modifier.height(16.dp))

                Button(
                    onClick = {
                        val needed = mutableListOf<String>()
                        if (ContextCompat.checkSelfPermission(context, Manifest.permission.RECEIVE_SMS)
                            != PackageManager.PERMISSION_GRANTED
                        ) {
                            needed.add(Manifest.permission.RECEIVE_SMS)
                        }
                        if (ContextCompat.checkSelfPermission(context, Manifest.permission.READ_SMS)
                            != PackageManager.PERMISSION_GRANTED
                        ) {
                            needed.add(Manifest.permission.READ_SMS)
                        }
                        if (Build.VERSION.SDK_INT >= 33 &&
                            ContextCompat.checkSelfPermission(context, Manifest.permission.POST_NOTIFICATIONS)
                            != PackageManager.PERMISSION_GRANTED
                        ) {
                            needed.add(Manifest.permission.POST_NOTIFICATIONS)
                        }
                        if (needed.isEmpty()) {
                            startMonitoring(context, serverUrl)
                            isMonitoring = true
                        } else {
                            permissionLauncher.launch(needed.toTypedArray())
                        }
                    },
                    modifier = Modifier.fillMaxWidth(),
                    colors = if (isMonitoring) {
                        ButtonDefaults.buttonColors(
                            containerColor = MaterialTheme.colorScheme.error
                        )
                    } else {
                        ButtonDefaults.buttonColors()
                    }
                ) {
                    Text(if (isMonitoring) "Stop Monitoring" else "Start Monitoring")
                }

                if (isMonitoring) {
                    Card(
                        modifier = Modifier.fillMaxWidth(),
                        colors = CardDefaults.cardColors(
                            containerColor = MaterialTheme.colorScheme.primaryContainer
                        )
                    ) {
                        Text(
                            text = "Monitoring active. Verification codes will be forwarded to your paired desktop.",
                            modifier = Modifier.padding(16.dp)
                        )
                    }
                }
            }
        }
    }

    private fun startMonitoring(context: android.content.Context, serverUrl: String) {
        val intent = Intent(context, SmsMonitorService::class.java).apply {
            putExtra("server_url", serverUrl)
        }
        ContextCompat.startForegroundService(context, intent)
    }
}
