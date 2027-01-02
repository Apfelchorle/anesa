package com.github.apfelchorle.anesa

import android.os.Bundle
import androidx.activity.enableEdgeToEdge

class MainActivity : TauriActivity() {
  // Implemented in src/android_tls.rs.
  private external fun initTls(context: android.content.Context)

  override fun onCreate(savedInstanceState: Bundle?) {
    System.loadLibrary("hayase_tauri_lib")
    initTls(applicationContext)
    enableEdgeToEdge()
    super.onCreate(savedInstanceState)
  }
}
