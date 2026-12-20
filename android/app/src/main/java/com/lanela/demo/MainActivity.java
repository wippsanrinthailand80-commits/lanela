package com.lanela.demo;

import android.app.Activity;
import android.os.Bundle;
import android.widget.TextView;

public class MainActivity extends Activity {
    static {
        System.loadLibrary("lanela_jni");
    }

    private native String lanelaVersion();
    private native boolean renderDemo(String path);

    @Override
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);

        TextView view = new TextView(this);
        view.setText("lanela " + lanelaVersion() + "\nRendering demo frame...");
        view.setTextSize(18f);
        setContentView(view);

        String path = new java.io.File(getFilesDir(), "frame.png").getAbsolutePath();
        boolean ok = renderDemo(path);
        view.setText("lanela " + lanelaVersion() + "\nFrame: " + (ok ? "saved to " + path : "failed"));
    }
}
