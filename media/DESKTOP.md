# Complete Wispr Flow-like UI with Real-time Waveform Visualizer

## Project Structure

```
wispr-clone/
├── src-tauri/
│   ├── src/
│   │   ├── main.rs
│   │   ├── lib.rs
│   │   ├── audio.rs
│   │   └── transcribe.rs
│   ├── Cargo.toml
│   └── tauri.conf.json
├── src/
│   ├── index.html
│   ├── styles.css
│   └── main.js
└── package.json
```

---

## 1. Frontend HTML (src/index.html)

```html
<!DOCTYPE html>
<html lang="en">
<head>
  <meta charset="UTF-8">
  <meta name="viewport" content="width=device-width, initial-scale=1.0">
  <title>Wispr Clone</title>
  <link rel="stylesheet" href="styles.css">
</head>
<body>
  <div class="recorder-container" id="recorder">
    <!-- Recording State -->
    <div class="recorder-pill" id="recording-pill">
      <!-- Status Indicator -->
      <div class="status-indicator">
        <div class="status-dot"></div>
        <div class="status-ring"></div>
      </div>

      <!-- Waveform Visualizer -->
      <div class="waveform-container">
        <canvas id="waveform" width="200" height="40"></canvas>
      </div>

      <!-- Status Text -->
      <div class="status-text">
        <span id="status-label">Listening...</span>
        <span id="duration">0:00</span>
      </div>

      <!-- Cancel Hint -->
      <div class="cancel-hint">
        <kbd>ESC</kbd> to cancel
      </div>
    </div>

    <!-- Processing State -->
    <div class="processing-pill hidden" id="processing-pill">
      <div class="spinner"></div>
      <span>Transcribing...</span>
    </div>

    <!-- Success State -->
    <div class="success-pill hidden" id="success-pill">
      <svg class="checkmark" viewBox="0 0 24 24">
        <path d="M9 16.17L4.83 12l-1.42 1.41L9 19 21 7l-1.41-1.41z"/>
      </svg>
      <span id="transcribed-preview">Text typed!</span>
    </div>
  </div>

  <script type="module" src="main.js"></script>
</body>
</html>
```

---

## 2. Complete CSS Styling (src/styles.css)

```css
/* ============================================
   ROOT VARIABLES
   ============================================ */
:root {
  --bg-primary: rgba(18, 18, 20, 0.95);
  --bg-secondary: rgba(30, 30, 35, 0.9);
  --accent-red: #ff4757;
  --accent-green: #2ed573;
  --accent-blue: #5352ed;
  --text-primary: #ffffff;
  --text-secondary: rgba(255, 255, 255, 0.6);
  --border-color: rgba(255, 255, 255, 0.1);
  --shadow: 0 8px 32px rgba(0, 0, 0, 0.4);
  --blur: blur(20px);
}

/* ============================================
   RESET & BASE
   ============================================ */
* {
  margin: 0;
  padding: 0;
  box-sizing: border-box;
}

body {
  font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, sans-serif;
  background: transparent;
  overflow: hidden;
  user-select: none;
  -webkit-user-select: none;
}

/* Make window draggable except interactive elements */
body {
  -webkit-app-region: drag;
}

button, input, canvas, kbd {
  -webkit-app-region: no-drag;
}

/* ============================================
   RECORDER CONTAINER
   ============================================ */
.recorder-container {
  position: fixed;
  bottom: 20px;
  left: 50%;
  transform: translateX(-50%);
  display: flex;
  justify-content: center;
  align-items: center;
}

/* ============================================
   RECORDER PILL - MAIN RECORDING UI
   ============================================ */
.recorder-pill {
  display: flex;
  align-items: center;
  gap: 16px;
  background: var(--bg-primary);
  backdrop-filter: var(--blur);
  -webkit-backdrop-filter: var(--blur);
  border: 1px solid var(--border-color);
  border-radius: 60px;
  padding: 12px 24px;
  box-shadow: var(--shadow);
  animation: slideUp 0.3s cubic-bezier(0.16, 1, 0.3, 1);
}

@keyframes slideUp {
  from {
    opacity: 0;
    transform: translateY(20px);
  }
  to {
    opacity: 1;
    transform: translateY(0);
  }
}

/* ============================================
   STATUS INDICATOR (RED DOT)
   ============================================ */
.status-indicator {
  position: relative;
  width: 16px;
  height: 16px;
  display: flex;
  align-items: center;
  justify-content: center;
}

.status-dot {
  width: 10px;
  height: 10px;
  background: var(--accent-red);
  border-radius: 50%;
  z-index: 2;
  animation: pulse-dot 1.5s ease-in-out infinite;
}

.status-ring {
  position: absolute;
  width: 16px;
  height: 16px;
  border: 2px solid var(--accent-red);
  border-radius: 50%;
  opacity: 0;
  animation: pulse-ring 1.5s ease-out infinite;
}

@keyframes pulse-dot {
  0%, 100% {
    transform: scale(1);
    opacity: 1;
  }
  50% {
    transform: scale(1.1);
    opacity: 0.8;
  }
}

@keyframes pulse-ring {
  0% {
    transform: scale(1);
    opacity: 0.6;
  }
  100% {
    transform: scale(2);
    opacity: 0;
  }
}

/* ============================================
   WAVEFORM VISUALIZER
   ============================================ */
.waveform-container {
  width: 200px;
  height: 40px;
  display: flex;
  align-items: center;
  justify-content: center;
  overflow: hidden;
  border-radius: 8px;
  background: var(--bg-secondary);
  padding: 4px 8px;
}

#waveform {
  width: 100%;
  height: 100%;
}

/* ============================================
   STATUS TEXT
   ============================================ */
.status-text {
  display: flex;
  flex-direction: column;
  gap: 2px;
  min-width: 80px;
}

#status-label {
  color: var(--text-primary);
  font-size: 14px;
  font-weight: 500;
}

#duration {
  color: var(--text-secondary);
  font-size: 12px;
  font-variant-numeric: tabular-nums;
}

/* ============================================
   CANCEL HINT
   ============================================ */
.cancel-hint {
  display: flex;
  align-items: center;
  gap: 6px;
  color: var(--text-secondary);
  font-size: 11px;
  margin-left: 8px;
  padding-left: 16px;
  border-left: 1px solid var(--border-color);
}

kbd {
  background: var(--bg-secondary);
  border: 1px solid var(--border-color);
  border-radius: 4px;
  padding: 2px 6px;
  font-size: 10px;
  font-family: inherit;
  color: var(--text-secondary);
}

/* ============================================
   PROCESSING PILL
   ============================================ */
.processing-pill {
  display: flex;
  align-items: center;
  gap: 12px;
  background: var(--bg-primary);
  backdrop-filter: var(--blur);
  border: 1px solid var(--border-color);
  border-radius: 60px;
  padding: 14px 28px;
  box-shadow: var(--shadow);
  color: var(--text-primary);
  font-size: 14px;
  animation: slideUp 0.3s cubic-bezier(0.16, 1, 0.3, 1);
}

.spinner {
  width: 18px;
  height: 18px;
  border: 2px solid var(--border-color);
  border-top-color: var(--accent-blue);
  border-radius: 50%;
  animation: spin 0.8s linear infinite;
}

@keyframes spin {
  to {
    transform: rotate(360deg);
  }
}

/* ============================================
   SUCCESS PILL
   ============================================ */
.success-pill {
  display: flex;
  align-items: center;
  gap: 10px;
  background: var(--bg-primary);
  backdrop-filter: var(--blur);
  border: 1px solid rgba(46, 213, 115, 0.3);
  border-radius: 60px;
  padding: 14px 28px;
  box-shadow: var(--shadow);
  color: var(--text-primary);
  font-size: 14px;
  animation: successPop 0.4s cubic-bezier(0.16, 1, 0.3, 1);
}

@keyframes successPop {
  0% {
    opacity: 0;
    transform: scale(0.8);
  }
  50% {
    transform: scale(1.05);
  }
  100% {
    opacity: 1;
    transform: scale(1);
  }
}

.checkmark {
  width: 20px;
  height: 20px;
  fill: var(--accent-green);
}

#transcribed-preview {
  max-width: 200px;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

/* ============================================
   UTILITY CLASSES
   ============================================ */
.hidden {
  display: none !important;
}

/* ============================================
   ALTERNATIVE: BAR WAVEFORM (CSS-only fallback)
   ============================================ */
.waveform-bars {
  display: flex;
  align-items: center;
  justify-content: center;
  gap: 3px;
  height: 40px;
  padding: 0 10px;
}

.waveform-bars span {
  width: 4px;
  background: linear-gradient(180deg, var(--accent-red), var(--accent-blue));
  border-radius: 2px;
  animation: wave 0.8s ease-in-out infinite;
}

.waveform-bars span:nth-child(1) { animation-delay: 0.0s; }
.waveform-bars span:nth-child(2) { animation-delay: 0.1s; }
.waveform-bars span:nth-child(3) { animation-delay: 0.2s; }
.waveform-bars span:nth-child(4) { animation-delay: 0.3s; }
.waveform-bars span:nth-child(5) { animation-delay: 0.4s; }
.waveform-bars span:nth-child(6) { animation-delay: 0.5s; }
.waveform-bars span:nth-child(7) { animation-delay: 0.4s; }
.waveform-bars span:nth-child(8) { animation-delay: 0.3s; }
.waveform-bars span:nth-child(9) { animation-delay: 0.2s; }
.waveform-bars span:nth-child(10) { animation-delay: 0.1s; }

@keyframes wave {
  0%, 100% {
    height: 8px;
    opacity: 0.5;
  }
  50% {
    height: 32px;
    opacity: 1;
  }
}
```

---

## 3. JavaScript with Real-time Waveform (src/main.js)

```javascript
// ============================================
// IMPORTS
// ============================================
const { listen, emit } = window.__TAURI__.event;
const { invoke } = window.__TAURI__.core;

// ============================================
// DOM ELEMENTS
// ============================================
const recordingPill = document.getElementById('recording-pill');
const processingPill = document.getElementById('processing-pill');
const successPill = document.getElementById('success-pill');
const statusLabel = document.getElementById('status-label');
const durationDisplay = document.getElementById('duration');
const transcribedPreview = document.getElementById('transcribed-preview');
const waveformCanvas = document.getElementById('waveform');
const ctx = waveformCanvas.getContext('2d');

// ============================================
// STATE
// ============================================
let isRecording = false;
let audioContext = null;
let analyser = null;
let microphone = null;
let animationId = null;
let startTime = null;
let durationInterval = null;

// ============================================
// WAVEFORM VISUALIZER CLASS
// ============================================
class WaveformVisualizer {
  constructor(canvas, analyser) {
    this.canvas = canvas;
    this.ctx = canvas.getContext('2d');
    this.analyser = analyser;
    this.dataArray = new Uint8Array(analyser.frequencyBinCount);
    this.isRunning = false;
    
    // High DPI support
    this.setupCanvas();
  }

  setupCanvas() {
    const dpr = window.devicePixelRatio || 1;
    const rect = this.canvas.getBoundingClientRect();
    
    this.canvas.width = rect.width * dpr;
    this.canvas.height = rect.height * dpr;
    
    this.ctx.scale(dpr, dpr);
    this.width = rect.width;
    this.height = rect.height;
  }

  start() {
    this.isRunning = true;
    this.draw();
  }

  stop() {
    this.isRunning = false;
    if (animationId) {
      cancelAnimationFrame(animationId);
    }
    this.drawIdle();
  }

  draw() {
    if (!this.isRunning) return;

    animationId = requestAnimationFrame(() => this.draw());

    this.analyser.getByteTimeDomainData(this.dataArray);

    // Clear canvas
    this.ctx.clearRect(0, 0, this.width, this.height);

    // Create gradient
    const gradient = this.ctx.createLinearGradient(0, 0, this.width, 0);
    gradient.addColorStop(0, '#ff4757');
    gradient.addColorStop(0.5, '#5352ed');
    gradient.addColorStop(1, '#ff4757');

    // Draw waveform
    this.ctx.lineWidth = 2;
    this.ctx.strokeStyle = gradient;
    this.ctx.beginPath();

    const sliceWidth = this.width / this.dataArray.length;
    let x = 0;

    for (let i = 0; i < this.dataArray.length; i++) {
      const v = this.dataArray[i] / 128.0;
      const y = (v * this.height) / 2;

      if (i === 0) {
        this.ctx.moveTo(x, y);
      } else {
        this.ctx.lineTo(x, y);
      }

      x += sliceWidth;
    }

    this.ctx.lineTo(this.width, this.height / 2);
    this.ctx.stroke();

    // Add glow effect
    this.ctx.shadowColor = '#5352ed';
    this.ctx.shadowBlur = 10;
    this.ctx.stroke();
    this.ctx.shadowBlur = 0;
  }

  drawIdle() {
    this.ctx.clearRect(0, 0, this.width, this.height);
    
    this.ctx.strokeStyle = 'rgba(255, 255, 255, 0.2)';
    this.ctx.lineWidth = 2;
    this.ctx.beginPath();
    this.ctx.moveTo(0, this.height / 2);
    this.ctx.lineTo(this.width, this.height / 2);
    this.ctx.stroke();
  }
}

// ============================================
// BAR VISUALIZER (ALTERNATIVE STYLE)
// ============================================
class BarVisualizer {
  constructor(canvas, analyser) {
    this.canvas = canvas;
    this.ctx = canvas.getContext('2d');
    this.analyser = analyser;
    this.dataArray = new Uint8Array(analyser.frequencyBinCount);
    this.isRunning = false;
    this.barCount = 32;
    
    this.setupCanvas();
  }

  setupCanvas() {
    const dpr = window.devicePixelRatio || 1;
    const rect = this.canvas.getBoundingClientRect();
    
    this.canvas.width = rect.width * dpr;
    this.canvas.height = rect.height * dpr;
    
    this.ctx.scale(dpr, dpr);
    this.width = rect.width;
    this.height = rect.height;
  }

  start() {
    this.isRunning = true;
    this.draw();
  }

  stop() {
    this.isRunning = false;
    if (animationId) {
      cancelAnimationFrame(animationId);
    }
  }

  draw() {
    if (!this.isRunning) return;

    animationId = requestAnimationFrame(() => this.draw());

    this.analyser.getByteFrequencyData(this.dataArray);

    this.ctx.clearRect(0, 0, this.width, this.height);

    const barWidth = (this.width / this.barCount) - 2;
    const step = Math.floor(this.dataArray.length / this.barCount);

    for (let i = 0; i < this.barCount; i++) {
      const value = this.dataArray[i * step];
      const percent = value / 255;
      const barHeight = Math.max(4, percent * this.height * 0.9);

      const x = i * (barWidth + 2);
      const y = (this.height - barHeight) / 2;

      // Create gradient for each bar
      const gradient = this.ctx.createLinearGradient(0, y, 0, y + barHeight);
      gradient.addColorStop(0, '#ff4757');
      gradient.addColorStop(1, '#5352ed');

      this.ctx.fillStyle = gradient;
      this.ctx.beginPath();
      this.ctx.roundRect(x, y, barWidth, barHeight, 2);
      this.ctx.fill();
    }
  }
}

// ============================================
// AUDIO FUNCTIONS
// ============================================
let visualizer = null;

async function startAudioCapture() {
  try {
    audioContext = new (window.AudioContext || window.webkitAudioContext)();
    
    const stream = await navigator.mediaDevices.getUserMedia({ 
      audio: {
        echoCancellation: true,
        noiseSuppression: true,
        autoGainControl: true
      } 
    });

    microphone = audioContext.createMediaStreamSource(stream);
    analyser = audioContext.createAnalyser();
    analyser.fftSize = 256;
    analyser.smoothingTimeConstant = 0.8;

    microphone.connect(analyser);

    // Choose visualizer style
    visualizer = new WaveformVisualizer(waveformCanvas, analyser);
    // OR: visualizer = new BarVisualizer(waveformCanvas, analyser);
    
    visualizer.start();

  } catch (error) {
    console.error('Error accessing microphone:', error);
    statusLabel.textContent = 'Mic Error';
  }
}

function stopAudioCapture() {
  if (visualizer) {
    visualizer.stop();
  }
  
  if (microphone) {
    microphone.disconnect();
  }
  
  if (audioContext) {
    audioContext.close();
  }
  
  audioContext = null;
  analyser = null;
  microphone = null;
}

// ============================================
// DURATION TIMER
// ============================================
function startTimer() {
  startTime = Date.now();
  durationInterval = setInterval(() => {
    const elapsed = Math.floor((Date.now() - startTime) / 1000);
    const minutes = Math.floor(elapsed / 60);
    const seconds = elapsed % 60;
    durationDisplay.textContent = `${minutes}:${seconds.toString().padStart(2, '0')}`;
  }, 100);
}

function stopTimer() {
  if (durationInterval) {
    clearInterval(durationInterval);
    durationInterval = null;
  }
}

// ============================================
// UI STATE MANAGEMENT
// ============================================
function showRecording() {
  recordingPill.classList.remove('hidden');
  processingPill.classList.add('hidden');
  successPill.classList.add('hidden');
  statusLabel.textContent = 'Listening...';
  durationDisplay.textContent = '0:00';
}

function showProcessing() {
  recordingPill.classList.add('hidden');
  processingPill.classList.remove('hidden');
  successPill.classList.add('hidden');
}

function showSuccess(text) {
  recordingPill.classList.add('hidden');
  processingPill.classList.add('hidden');
  successPill.classList.remove('hidden');
  transcribedPreview.textContent = text || 'Text typed!';
  
  // Auto-hide after 2 seconds
  setTimeout(() => {
    successPill.classList.add('hidden');
  }, 2000);
}

// ============================================
// TAURI EVENT LISTENERS
// ============================================
async function setupEventListeners() {
  // Listen for recording start
  await listen('start-recording', async () => {
    console.log('Recording started');
    isRecording = true;
    showRecording();
    startTimer();
    await startAudioCapture();
  });

  // Listen for recording stop
  await listen('stop-recording', async () => {
    console.log('Recording stopped');
    isRecording = false;
    stopTimer();
    stopAudioCapture();
    showProcessing();
    
    // The backend will emit 'transcription-complete' when done
  });

  // Listen for transcription result
  await listen('transcription-complete', (event) => {
    const text = event.payload;
    console.log('Transcription:', text);
    showSuccess(text);
  });

  // Listen for errors
  await listen('transcription-error', (event) => {
    console.error('Transcription error:', event.payload);
    statusLabel.textContent = 'Error';
  });
}

// ============================================
// KEYBOARD SHORTCUTS (for ESC to cancel)
// ============================================
document.addEventListener('keydown', async (e) => {
  if (e.key === 'Escape' && isRecording) {
    await invoke('cancel_recording');
    stopTimer();
    stopAudioCapture();
    recordingPill.classList.add('hidden');
  }
});

// ============================================
// INITIALIZE
// ============================================
document.addEventListener('DOMContentLoaded', () => {
  setupEventListeners();
  
  // Initially hide the UI (will be shown by Tauri events)
  recordingPill.classList.add('hidden');
  processingPill.classList.add('hidden');
  successPill.classList.add('hidden');
});
```

---

## 4. Complete Tauri Backend (src-tauri/src/lib.rs)

```rust
use tauri::{Manager, Emitter};
use tauri_plugin_global_shortcut::{
    Code, GlobalShortcutExt, Modifiers, Shortcut, ShortcutState,
};
use tauri_plugin_positioner::{Position, WindowExt};
use std::sync::{Arc, Mutex};
use std::sync::atomic::{AtomicBool, Ordering};

mod audio;
mod transcribe;

// Shared state
struct AppState {
    is_recording: AtomicBool,
    audio_buffer: Mutex<Vec<f32>>,
}

#[tauri::command]
fn cancel_recording(state: tauri::State<Arc<AppState>>) {
    state.is_recording.store(false, Ordering::SeqCst);
    state.audio_buffer.lock().unwrap().clear();
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let app_state = Arc::new(AppState {
        is_recording: AtomicBool::new(false),
        audio_buffer: Mutex::new(Vec::new()),
    });

    tauri::Builder::default()
        .plugin(tauri_plugin_positioner::init())
        .manage(app_state.clone())
        .setup(move |app| {
            // Position window at bottom center
            if let Some(window) = app.get_webview_window("recorder") {
                let _ = window.as_ref().window().move_window(Position::BottomCenter);
            }

            // Register Ctrl+Win shortcut
            let ctrl_win = Shortcut::new(Some(Modifiers::CONTROL | Modifiers::SUPER), Code::None);
            
            let app_handle = app.handle().clone();
            let state = app_state.clone();

            app.handle().plugin(
                tauri_plugin_global_shortcut::Builder::new()
                    .with_handler(move |_app, shortcut, event| {
                        if shortcut == &ctrl_win {
                            match event.state() {
                                ShortcutState::Pressed => {
                                    // Start recording
                                    state.is_recording.store(true, Ordering::SeqCst);
                                    
                                    if let Some(window) = app_handle.get_webview_window("recorder") {
                                        let _ = window.show();
                                        let _ = window.set_focus();
                                    }
                                    
                                    let _ = app_handle.emit("start-recording", ());
                                    
                                    // Start audio capture in background
                                    let state_clone = state.clone();
                                    let handle_clone = app_handle.clone();
                                    std::thread::spawn(move || {
                                        audio::capture_audio(state_clone, handle_clone);
                                    });
                                }
                                ShortcutState::Released => {
                                    // Stop recording
                                    state.is_recording.store(false, Ordering::SeqCst);
                                    
                                    let _ = app_handle.emit("stop-recording", ());
                                    
                                    // Start transcription
                                    let state_clone = state.clone();
                                    let handle_clone = app_handle.clone();
                                    std::thread::spawn(move || {
                                        let buffer = state_clone.audio_buffer.lock().unwrap().clone();
                                        
                                        match transcribe::transcribe_audio(&buffer) {
                                            Ok(text) => {
                                                let _ = handle_clone.emit("transcription-complete", &text);
                                                
                                                // Type the text
                                                transcribe::type_text(&text);
                                                
                                                // Hide window after delay
                                                std::thread::sleep(std::time::Duration::from_secs(2));
                                                if let Some(window) = handle_clone.get_webview_window("recorder") {
                                                    let _ = window.hide();
                                                }
                                            }
                                            Err(e) => {
                                                let _ = handle_clone.emit("transcription-error", e.to_string());
                                            }
                                        }
                                        
                                        state_clone.audio_buffer.lock().unwrap().clear();
                                    });
                                }
                            }
                        }
                    })
                    .build(),
            )?;

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![cancel_recording])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
```

---

## 5. Audio Capture Module (src-tauri/src/audio.rs)

```rust
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use std::sync::{Arc, atomic::Ordering};
use tauri::{AppHandle, Emitter};

use crate::AppState;

const SAMPLE_RATE: u32 = 16000;

pub fn capture_audio(state: Arc<AppState>, app_handle: AppHandle) {
    let host = cpal::default_host();
    
    let device = match host.default_input_device() {
        Some(d) => d,
        None => {
            let _ = app_handle.emit("transcription-error", "No input device found");
            return;
        }
    };

    let config = cpal::StreamConfig {
        channels: 1,
        sample_rate: cpal::SampleRate(SAMPLE_RATE),
        buffer_size: cpal::BufferSize::Default,
    };

    let state_clone = state.clone();

    let stream = match device.build_input_stream(
        &config,
        move |data: &[f32], _: &cpal::InputCallbackInfo| {
            if state_clone.is_recording.load(Ordering::SeqCst) {
                let mut buffer = state_clone.audio_buffer.lock().unwrap();
                buffer.extend_from_slice(data);
            }
        },
        |err| eprintln!("Audio stream error: {}", err),
        None,
    ) {
        Ok(s) => s,
        Err(e) => {
            let _ = app_handle.emit("transcription-error", format!("Stream error: {}", e));
            return;
        }
    };

    if let Err(e) = stream.play() {
        let _ = app_handle.emit("transcription-error", format!("Play error: {}", e));
        return;
    }

    // Keep stream alive while recording
    while state.is_recording.load(Ordering::SeqCst) {
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
}
```

---

## 6. Transcription Module (src-tauri/src/transcribe.rs)

```rust
use whisper_rs::{FullParams, SamplingStrategy, WhisperContext, WhisperContextParameters};
use enigo::{Enigo, Keyboard, Settings};
use anyhow::Result;

pub fn transcribe_audio(samples: &[f32]) -> Result<String> {
    if samples.is_empty() {
        return Ok(String::new());
    }

    let ctx = WhisperContext::new_with_params(
        "models/ggml-base.bin",
        WhisperContextParameters::default(),
    )?;

    let mut state = ctx.create_state()?;

    let mut params = FullParams::new(SamplingStrategy::Greedy { best_of: 1 });
    params.set_language(Some("en"));
    params.set_print_progress(false);
    params.set_print_realtime(false);
    params.set_translate(false);

    state.full(params, samples)?;

    let mut result = String::new();
    let num_segments = state.full_n_segments()?;
    
    for i in 0..num_segments {
        let segment = state.full_get_segment_text(i)?;
        result.push_str(segment.trim());
        result.push(' ');
    }

    Ok(result.trim().to_string())
}

pub fn type_text(text: &str) {
    if text.is_empty() {
        return;
    }

    // Small delay to ensure focus is on target window
    std::thread::sleep(std::time::Duration::from_millis(100));

    if let Ok(mut enigo) = Enigo::new(&Settings::default()) {
        let _ = enigo.text(text);
    }
}
```

---

## 7. Updated Cargo.toml

```toml
[package]
name = "wispr-clone"
version = "0.1.0"
edition = "2021"

[dependencies]
tauri = { version = "2", features = [] }
tauri-plugin-global-shortcut = "2"
tauri-plugin-positioner = "2"
whisper-rs = "0.12"
cpal = "0.15"
enigo = "0.2"
anyhow = "1.0"
serde = { version = "1", features = ["derive"] }
serde_json = "1"

[features]
default = ["custom-protocol"]
custom-protocol = ["tauri/custom-protocol"]
```

---

## Final Result Preview

| State | Appearance |
|-------|------------|
| **Recording** | Pill with red pulsing dot + live waveform + duration |
| **Processing** | Spinner with "Transcribing..." text |
| **Success** | Green checkmark with text preview |

---

Would you like me to add:
1. **Settings panel** for model selection/language?
2. **System tray** integration?
3. **History log** of all transcriptions?