package com.astracore.phoenix;

import android.Manifest;
import android.app.Activity;
import android.content.Intent;
import android.content.SharedPreferences;
import android.content.pm.PackageManager;
import android.graphics.Color;
import android.graphics.Typeface;
import android.graphics.drawable.GradientDrawable;
import android.media.MediaPlayer;
import android.media.PlaybackParams;
import android.net.Uri;
import android.os.Build;
import android.os.Bundle;
import android.os.Environment;
import android.os.Handler;
import android.os.Looper;
import android.provider.Settings;
import android.text.TextUtils;
import android.view.Gravity;
import android.view.SurfaceHolder;
import android.view.SurfaceView;
import android.view.View;
import android.view.ViewGroup;
import android.widget.Button;
import android.widget.EditText;
import android.widget.FrameLayout;
import android.widget.LinearLayout;
import android.widget.ScrollView;
import android.widget.SeekBar;
import android.widget.TextView;
import android.widget.Toast;

import org.json.JSONArray;
import org.json.JSONObject;

import java.io.BufferedReader;
import java.io.File;
import java.io.FileReader;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.Comparator;
import java.util.List;

public class MainActivity extends Activity implements SurfaceHolder.Callback {

    private static final int BG = Color.parseColor("#0A0D16");
    private static final int TOP_BG = Color.parseColor("#0D111C");
    private static final int CARD = Color.parseColor("#141A28");
    private static final int CARD_ALT = Color.parseColor("#1B2234");
    private static final int ACCENT = Color.parseColor("#528BFF");
    private static final int GREEN = Color.parseColor("#34C759");
    private static final int MUTED = Color.parseColor("#8E98AF");

    private FrameLayout contentContainer;
    private LinearLayout homeView, playerView, filesView, settingsView;
    private LinearLayout libraryListContainer, filesListContainer, rootsListContainer;
    private TextView statsMediaText, continueTitleText, continueSubText;
    private Button resumeHeroBtn;

    // Player UI
    private SurfaceView surfaceView;
    private SurfaceHolder surfaceHolder;
    private MediaPlayer mediaPlayer;
    private TextView playerTitleText, timeText, subtitleOverlayText;
    private SeekBar seekBar;
    private Button playPauseBtn, speedBtn;
    private boolean surfaceReady = false;
    private String currentVideoPath = "";
    private long pendingSeekMs = 0;
    private float currentSpeed = 1.0f;

    // State
    private SharedPreferences prefs;
    private String dbPath;
    private File currentBrowseDir = new File("/storage/emulated/0");
    private JSONArray cachedEpisodes = new JSONArray();
    private final List<SrtCue> srtCues = new ArrayList<>();
    private final Handler handler = new Handler(Looper.getMainLooper());
    private long lastSaveSec = 0;

    private static class SrtCue {
        long startMs, endMs;
        String text;
        SrtCue(long s, long e, String t) { startMs = s; endMs = e; text = t; }
    }

    @Override
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);
        prefs = getSharedPreferences("phoenix_prefs", MODE_PRIVATE);
        dbPath = new File(getFilesDir(), "phoenix.json").getAbsolutePath();

        if (!prefs.contains("roots")) {
            prefs.edit().putString("roots", "/storage/emulated/0/.Anime|/storage/emulated/0/.anime|/storage/emulated/0/Movies|/storage/emulated/0/Download").apply();
        }

        buildRootLayout();
        requestStoragePermissions();
        refreshLibrary();
        startTicker();
    }

    private void requestStoragePermissions() {
        if (Build.VERSION.SDK_INT >= 33) {
            if (checkSelfPermission(Manifest.permission.READ_MEDIA_VIDEO) != PackageManager.PERMISSION_GRANTED) {
                requestPermissions(new String[]{Manifest.permission.READ_MEDIA_VIDEO}, 101);
            }
        } else if (Build.VERSION.SDK_INT >= 23) {
            if (checkSelfPermission(Manifest.permission.READ_EXTERNAL_STORAGE) != PackageManager.PERMISSION_GRANTED) {
                requestPermissions(new String[]{Manifest.permission.READ_EXTERNAL_STORAGE}, 101);
            }
        }
    }

    private void openAllFilesAccess() {
        if (Build.VERSION.SDK_INT >= 30) {
            try {
                Intent intent = new Intent(Settings.ACTION_MANAGE_APP_ALL_FILES_ACCESS_PERMISSION);
                intent.setData(Uri.parse("package:" + getPackageName()));
                startActivity(intent);
            } catch (Exception e) {
                startActivity(new Intent(Settings.ACTION_MANAGE_ALL_FILES_ACCESS_PERMISSION));
            }
        } else {
            requestStoragePermissions();
        }
    }

    private GradientDrawable roundBg(int color, int radiusDp) {
        GradientDrawable d = new GradientDrawable();
        d.setColor(color);
        d.setCornerRadius(dp(radiusDp));
        return d;
    }

    private int dp(int v) {
        return Math.round(v * getResources().getDisplayMetrics().density);
    }

    private void buildRootLayout() {
        LinearLayout root = new LinearLayout(this);
        root.setOrientation(LinearLayout.VERTICAL);
        root.setBackgroundColor(BG);
        root.setFitsSystemWindows(true);

        // Top Bar
        LinearLayout topBar = new LinearLayout(this);
        topBar.setOrientation(LinearLayout.HORIZONTAL);
        topBar.setBackgroundColor(TOP_BG);
        topBar.setPadding(dp(16), dp(12), dp(16), dp(12));
        topBar.setGravity(Gravity.CENTER_VERTICAL);

        TextView badge = new TextView(this);
        badge.setText("P");
        badge.setTextColor(Color.WHITE);
        badge.setTypeface(Typeface.DEFAULT_BOLD);
        badge.setGravity(Gravity.CENTER);
        badge.setBackground(roundBg(ACCENT, 8));
        topBar.addView(badge, new LinearLayout.LayoutParams(dp(30), dp(30)));

        TextView title = new TextView(this);
        title.setText("  PHOENIX PLAYER");
        title.setTextColor(Color.WHITE);
        title.setTextSize(16);
        title.setTypeface(Typeface.DEFAULT_BOLD);
        LinearLayout.LayoutParams titleLp = new LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f);
        topBar.addView(title, titleLp);

        TextView enginePill = new TextView(this);
        enginePill.setText("Rust + Native 60fps");
        enginePill.setTextColor(GREEN);
        enginePill.setTextSize(11);
        enginePill.setPadding(dp(10), dp(4), dp(10), dp(4));
        enginePill.setBackground(roundBg(CARD_ALT, 12));
        topBar.addView(enginePill);

        root.addView(topBar, new LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT));

        // Center Content Container
        contentContainer = new FrameLayout(this);
        root.addView(contentContainer, new LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, 0, 1f));

        buildHomeTab();
        buildPlayerTab();
        buildFilesTab();
        buildSettingsTab();

        // Bottom Navigation Bar
        LinearLayout navBar = new LinearLayout(this);
        navBar.setOrientation(LinearLayout.HORIZONTAL);
        navBar.setBackgroundColor(TOP_BG);
        navBar.setPadding(dp(8), dp(8), dp(8), dp(10));

        String[] tabs = {"Home", "Player", "Files", "Storage"};
        for (int i = 0; i < tabs.length; i++) {
            final int idx = i;
            Button tabBtn = new Button(this);
            tabBtn.setText(tabs[i]);
            tabBtn.setTextColor(Color.WHITE);
            tabBtn.setTextSize(13);
            tabBtn.setAllCaps(false);
            tabBtn.setBackground(roundBg(CARD_ALT, 10));
            LinearLayout.LayoutParams lp = new LinearLayout.LayoutParams(0, dp(40), 1f);
            lp.setMargins(dp(4), 0, dp(4), 0);
            tabBtn.setOnClickListener(v -> switchTab(idx));
            navBar.addView(tabBtn, lp);
        }

        root.addView(navBar, new LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT));
        setContentView(root);
        switchTab(0);
    }

    private void switchTab(int idx) {
        homeView.setVisibility(idx == 0 ? View.VISIBLE : View.GONE);
        playerView.setVisibility(idx == 1 ? View.VISIBLE : View.GONE);
        filesView.setVisibility(idx == 2 ? View.VISIBLE : View.GONE);
        settingsView.setVisibility(idx == 3 ? View.VISIBLE : View.GONE);
        if (idx == 2) renderDirectory(currentBrowseDir);
        if (idx == 3) renderRootsList();
    }

    private void buildHomeTab() {
        ScrollView scroll = new ScrollView(this);
        homeView = new LinearLayout(this);
        homeView.setOrientation(LinearLayout.VERTICAL);
        homeView.setPadding(dp(16), dp(14), dp(16), dp(16));

        TextView welcome = new TextView(this);
        welcome.setText("Welcome back to Phoenix");
        welcome.setTextColor(Color.WHITE);
        welcome.setTextSize(22);
        welcome.setTypeface(Typeface.DEFAULT_BOLD);
        homeView.addView(welcome);

        // Continue Watching Card
        LinearLayout heroCard = new LinearLayout(this);
        heroCard.setOrientation(LinearLayout.VERTICAL);
        heroCard.setBackground(roundBg(CARD, 16));
        heroCard.setPadding(dp(16), dp(16), dp(16), dp(16));
        LinearLayout.LayoutParams heroLp = new LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT);
        heroLp.setMargins(0, dp(12), 0, dp(12));

        TextView cwTag = new TextView(this);
        cwTag.setText("CONTINUE WATCHING");
        cwTag.setTextColor(ACCENT);
        cwTag.setTextSize(11);
        cwTag.setTypeface(Typeface.DEFAULT_BOLD);
        heroCard.addView(cwTag);

        continueTitleText = new TextView(this);
        continueTitleText.setText("No Videos Found Yet");
        continueTitleText.setTextColor(Color.WHITE);
        continueTitleText.setTextSize(17);
        continueTitleText.setTypeface(Typeface.DEFAULT_BOLD);
        continueTitleText.setPadding(0, dp(6), 0, dp(2));
        heroCard.addView(continueTitleText);

        continueSubText = new TextView(this);
        continueSubText.setText("Tap Grant Storage Access if folders look empty.");
        continueSubText.setTextColor(MUTED);
        continueSubText.setTextSize(13);
        heroCard.addView(continueSubText);

        LinearLayout heroBtns = new LinearLayout(this);
        heroBtns.setOrientation(LinearLayout.HORIZONTAL);
        heroBtns.setPadding(0, dp(12), 0, 0);

        resumeHeroBtn = new Button(this);
        resumeHeroBtn.setText("Play Latest");
        resumeHeroBtn.setTextColor(Color.WHITE);
        resumeHeroBtn.setAllCaps(false);
        resumeHeroBtn.setBackground(roundBg(ACCENT, 10));
        heroBtns.addView(resumeHeroBtn);

        Button permBtn = new Button(this);
        permBtn.setText("Grant Storage Access");
        permBtn.setTextColor(Color.WHITE);
        permBtn.setAllCaps(false);
        permBtn.setBackground(roundBg(CARD_ALT, 10));
        LinearLayout.LayoutParams permLp = new LinearLayout.LayoutParams(ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT);
        permLp.setMargins(dp(8), 0, 0, 0);
        permBtn.setOnClickListener(v -> openAllFilesAccess());
        heroBtns.addView(permBtn, permLp);

        heroCard.addView(heroBtns);
        homeView.addView(heroCard, heroLp);

        // Library Header + Rescan
        LinearLayout libHead = new LinearLayout(this);
        libHead.setOrientation(LinearLayout.HORIZONTAL);
        libHead.setGravity(Gravity.CENTER_VERTICAL);

        statsMediaText = new TextView(this);
        statsMediaText.setText("Library (0 videos)");
        statsMediaText.setTextColor(Color.WHITE);
        statsMediaText.setTextSize(17);
        statsMediaText.setTypeface(Typeface.DEFAULT_BOLD);
        libHead.addView(statsMediaText, new LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f));

        Button rescanBtn = new Button(this);
        rescanBtn.setText("Rescan");
        rescanBtn.setTextColor(Color.WHITE);
        rescanBtn.setAllCaps(false);
        rescanBtn.setBackground(roundBg(CARD_ALT, 10));
        rescanBtn.setOnClickListener(v -> refreshLibrary());
        libHead.addView(rescanBtn);

        homeView.addView(libHead);

        libraryListContainer = new LinearLayout(this);
        libraryListContainer.setOrientation(LinearLayout.VERTICAL);
        libraryListContainer.setPadding(0, dp(8), 0, 0);
        homeView.addView(libraryListContainer);

        scroll.addView(homeView);
        contentContainer.addView(scroll);
    }

    private void buildPlayerTab() {
        playerView = new LinearLayout(this);
        playerView.setOrientation(LinearLayout.VERTICAL);
        playerView.setPadding(dp(12), dp(12), dp(12), dp(12));

        // Hardware Video Surface Container + Subtitle Overlay
        FrameLayout videoFrame = new FrameLayout(this);
        videoFrame.setBackgroundColor(Color.BLACK);
        int videoHeight = (int) (getResources().getDisplayMetrics().widthPixels * 9.0 / 16.0);
        LinearLayout.LayoutParams vfLp = new LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, Math.max(videoHeight, dp(210)));
        vfLp.setMargins(0, 0, 0, dp(12));

        surfaceView = new SurfaceView(this);
        surfaceHolder = surfaceView.getHolder();
        surfaceHolder.addCallback(this);
        videoFrame.addView(surfaceView, new FrameLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.MATCH_PARENT));

        subtitleOverlayText = new TextView(this);
        subtitleOverlayText.setTextColor(Color.WHITE);
        subtitleOverlayText.setTextSize(14);
        subtitleOverlayText.setGravity(Gravity.CENTER);
        subtitleOverlayText.setBackgroundColor(Color.parseColor("#99000000"));
        subtitleOverlayText.setPadding(dp(8), dp(4), dp(8), dp(4));
        subtitleOverlayText.setVisibility(View.GONE);
        FrameLayout.LayoutParams subLp = new FrameLayout.LayoutParams(ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT, Gravity.BOTTOM | Gravity.CENTER_HORIZONTAL);
        subLp.setMargins(dp(12), 0, dp(12), dp(12));
        videoFrame.addView(subtitleOverlayText, subLp);

        playerView.addView(videoFrame, vfLp);

        // Controls Card
        LinearLayout ctrlCard = new LinearLayout(this);
        ctrlCard.setOrientation(LinearLayout.VERTICAL);
        ctrlCard.setBackground(roundBg(CARD, 14));
        ctrlCard.setPadding(dp(14), dp(14), dp(14), dp(14));

        playerTitleText = new TextView(this);
        playerTitleText.setText("Select a video from Home or Files");
        playerTitleText.setTextColor(Color.WHITE);
        playerTitleText.setTextSize(16);
        playerTitleText.setTypeface(Typeface.DEFAULT_BOLD);
        ctrlCard.addView(playerTitleText);

        seekBar = new SeekBar(this);
        seekBar.setPadding(0, dp(10), 0, dp(6));
        seekBar.setOnSeekBarChangeListener(new SeekBar.OnSeekBarChangeListener() {
            @Override
            public void onProgressChanged(SeekBar sb, int progress, boolean fromUser) {
                if (fromUser && mediaPlayer != null) {
                    mediaPlayer.seekTo(progress);
                }
            }
            @Override public void onStartTrackingTouch(SeekBar sb) {}
            @Override public void onStopTrackingTouch(SeekBar sb) {}
        });
        ctrlCard.addView(seekBar);

        timeText = new TextView(this);
        timeText.setText("00:00 / 00:00");
        timeText.setTextColor(MUTED);
        timeText.setTextSize(12);
        ctrlCard.addView(timeText);

        LinearLayout btnRow = new LinearLayout(this);
        btnRow.setOrientation(LinearLayout.HORIZONTAL);
        btnRow.setPadding(0, dp(12), 0, 0);

        Button back10 = new Button(this);
        back10.setText("-10s");
        back10.setTextColor(Color.WHITE);
        back10.setBackground(roundBg(CARD_ALT, 10));
        back10.setOnClickListener(v -> {
            if (mediaPlayer != null) mediaPlayer.seekTo(Math.max(0, mediaPlayer.getCurrentPosition() - 10000));
        });
        btnRow.addView(back10);

        playPauseBtn = new Button(this);
        playPauseBtn.setText("Pause");
        playPauseBtn.setTextColor(Color.WHITE);
        playPauseBtn.setAllCaps(false);
        playPauseBtn.setBackground(roundBg(ACCENT, 10));
        LinearLayout.LayoutParams ppLp = new LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f);
        ppLp.setMargins(dp(8), 0, dp(8), 0);
        playPauseBtn.setOnClickListener(v -> {
            if (mediaPlayer != null) {
                if (mediaPlayer.isPlaying()) {
                    mediaPlayer.pause();
                    playPauseBtn.setText("Play");
                } else {
                    mediaPlayer.start();
                    playPauseBtn.setText("Pause");
                }
            }
        });
        btnRow.addView(playPauseBtn, ppLp);

        Button fwd10 = new Button(this);
        fwd10.setText("+10s");
        fwd10.setTextColor(Color.WHITE);
        fwd10.setBackground(roundBg(CARD_ALT, 10));
        fwd10.setOnClickListener(v -> {
            if (mediaPlayer != null) mediaPlayer.seekTo(Math.min(mediaPlayer.getDuration(), mediaPlayer.getCurrentPosition() + 10000));
        });
        btnRow.addView(fwd10);

        speedBtn = new Button(this);
        speedBtn.setText("1.0x");
        speedBtn.setTextColor(GREEN);
        speedBtn.setBackground(roundBg(CARD_ALT, 10));
        LinearLayout.LayoutParams spLp = new LinearLayout.LayoutParams(ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT);
        spLp.setMargins(dp(8), 0, 0, 0);
        speedBtn.setOnClickListener(v -> cycleSpeed());
        btnRow.addView(speedBtn, spLp);

        ctrlCard.addView(btnRow);
        playerView.addView(ctrlCard);
        contentContainer.addView(playerView);
    }

    private void cycleSpeed() {
        if (currentSpeed == 1.0f) currentSpeed = 1.25f;
        else if (currentSpeed == 1.25f) currentSpeed = 1.5f;
        else if (currentSpeed == 1.5f) currentSpeed = 2.0f;
        else currentSpeed = 1.0f;

        speedBtn.setText(currentSpeed + "x");
        if (mediaPlayer != null && Build.VERSION.SDK_INT >= 23) {
            try {
                PlaybackParams params = mediaPlayer.getPlaybackParams();
                params.setSpeed(currentSpeed);
                mediaPlayer.setPlaybackParams(params);
            } catch (Exception ignored) {}
        }
    }

    private void buildFilesTab() {
        filesView = new LinearLayout(this);
        filesView.setOrientation(LinearLayout.VERTICAL);
        filesView.setPadding(dp(16), dp(14), dp(16), dp(14));

        LinearLayout topRow = new LinearLayout(this);
        topRow.setOrientation(LinearLayout.HORIZONTAL);

        Button upBtn = new Button(this);
        upBtn.setText("Up Folder");
        upBtn.setTextColor(Color.WHITE);
        upBtn.setAllCaps(false);
        upBtn.setBackground(roundBg(CARD_ALT, 10));
        upBtn.setOnClickListener(v -> {
            File p = currentBrowseDir.getParentFile();
            if (p != null && p.canRead()) {
                currentBrowseDir = p;
                renderDirectory(currentBrowseDir);
            }
        });
        topRow.addView(upBtn);

        Button addRootBtn = new Button(this);
        addRootBtn.setText("Add This Folder to Library");
        addRootBtn.setTextColor(Color.WHITE);
        addRootBtn.setAllCaps(false);
        addRootBtn.setBackground(roundBg(ACCENT, 10));
        LinearLayout.LayoutParams arLp = new LinearLayout.LayoutParams(ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT);
        arLp.setMargins(dp(8), 0, 0, 0);
        addRootBtn.setOnClickListener(v -> {
            addScanRoot(currentBrowseDir.getAbsolutePath());
            Toast.makeText(this, "Added: " + currentBrowseDir.getName(), Toast.LENGTH_SHORT).show();
        });
        topRow.addView(addRootBtn, arLp);

        filesView.addView(topRow);

        ScrollView scroll = new ScrollView(this);
        filesListContainer = new LinearLayout(this);
        filesListContainer.setOrientation(LinearLayout.VERTICAL);
        filesListContainer.setPadding(0, dp(10), 0, 0);
        scroll.addView(filesListContainer);
        filesView.addView(scroll, new LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, 0, 1f));

        contentContainer.addView(filesView);
    }

    private void buildSettingsTab() {
        ScrollView scroll = new ScrollView(this);
        settingsView = new LinearLayout(this);
        settingsView.setOrientation(LinearLayout.VERTICAL);
        settingsView.setPadding(dp(16), dp(14), dp(16), dp(14));

        TextView head = new TextView(this);
        head.setText("Storage & Scan Folders");
        head.setTextColor(Color.WHITE);
        head.setTextSize(20);
        head.setTypeface(Typeface.DEFAULT_BOLD);
        settingsView.addView(head);

        Button grantBtn = new Button(this);
        grantBtn.setText("1. Open Android All Files Access Permission");
        grantBtn.setTextColor(Color.WHITE);
        grantBtn.setAllCaps(false);
        grantBtn.setBackground(roundBg(ACCENT, 10));
        LinearLayout.LayoutParams gLp = new LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT);
        gLp.setMargins(0, dp(10), 0, dp(10));
        grantBtn.setOnClickListener(v -> openAllFilesAccess());
        settingsView.addView(grantBtn, gLp);

        LinearLayout addRow = new LinearLayout(this);
        addRow.setOrientation(LinearLayout.HORIZONTAL);
        EditText pathInput = new EditText(this);
        pathInput.setText("/storage/emulated/0/");
        pathInput.setTextColor(Color.WHITE);
        pathInput.setBackground(roundBg(CARD_ALT, 8));
        pathInput.setPadding(dp(10), dp(8), dp(10), dp(8));
        addRow.addView(pathInput, new LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f));

        Button addBtn = new Button(this);
        addBtn.setText("Add");
        addBtn.setTextColor(Color.WHITE);
        addBtn.setBackground(roundBg(GREEN, 8));
        addBtn.setOnClickListener(v -> {
            addScanRoot(pathInput.getText().toString().trim());
            renderRootsList();
        });
        addRow.addView(addBtn);
        settingsView.addView(addRow);

        rootsListContainer = new LinearLayout(this);
        rootsListContainer.setOrientation(LinearLayout.VERTICAL);
        rootsListContainer.setPadding(0, dp(12), 0, 0);
        settingsView.addView(rootsListContainer);

        scroll.addView(settingsView);
        contentContainer.addView(scroll);
    }

    private void addScanRoot(String path) {
        if (path.isEmpty()) return;
        String current = prefs.getString("roots", "");
        List<String> list = new ArrayList<>(Arrays.asList(current.split("\\|")));
        if (!list.contains(path)) {
            list.add(path);
            prefs.edit().putString("roots", TextUtils.join("|", list)).apply();
        }
        refreshLibrary();
    }

    private void renderRootsList() {
        rootsListContainer.removeAllViews();
        String current = prefs.getString("roots", "");
        for (String r : current.split("\\|")) {
            if (r.trim().isEmpty()) continue;
            TextView tv = new TextView(this);
            tv.setText("• " + r);
            tv.setTextColor(Color.WHITE);
            tv.setBackground(roundBg(CARD, 10));
            tv.setPadding(dp(12), dp(10), dp(12), dp(10));
            LinearLayout.LayoutParams lp = new LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT);
            lp.setMargins(0, 0, 0, dp(6));
            rootsListContainer.addView(tv, lp);
        }
    }

    private void refreshLibrary() {
        String roots = prefs.getString("roots", "");
        try {
            String json = RustBridge.scanFolders(roots, dbPath);
            cachedEpisodes = new JSONArray(json);
        } catch (Exception e) {
            cachedEpisodes = new JSONArray();
        }

        statsMediaText.setText("Library (" + cachedEpisodes.length() + " videos)");
        libraryListContainer.removeAllViews();

        if (cachedEpisodes.length() > 0) {
            try {
                JSONObject first = cachedEpisodes.getJSONObject(0);
                final String p = first.getString("path");
                final long pos = first.optLong("pos_ms", 0);
                continueTitleText.setText(new File(p).getName());
                continueSubText.setText(first.optString("series", "Local Video"));
                resumeHeroBtn.setOnClickListener(v -> playVideo(p, pos));
            } catch (Exception ignored) {}
        }

        for (int i = 0; i < cachedEpisodes.length(); i++) {
            try {
                JSONObject ep = cachedEpisodes.getJSONObject(i);
                final String path = ep.getString("path");
                final long pos = ep.optLong("pos_ms", 0);
                String series = ep.optString("series", "Video");
                String fileName = new File(path).getName();

                LinearLayout card = new LinearLayout(this);
                card.setOrientation(LinearLayout.VERTICAL);
                card.setBackground(roundBg(CARD, 12));
                card.setPadding(dp(14), dp(12), dp(14), dp(12));

                TextView t1 = new TextView(this);
                t1.setText(fileName);
                t1.setTextColor(Color.WHITE);
                t1.setTextSize(14);
                t1.setTypeface(Typeface.DEFAULT_BOLD);
                card.addView(t1);

                TextView t2 = new TextView(this);
                t2.setText(series);
                t2.setTextColor(MUTED);
                t2.setTextSize(12);
                card.addView(t2);

                card.setOnClickListener(v -> playVideo(path, pos));
                LinearLayout.LayoutParams lp = new LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT);
                lp.setMargins(0, 0, 0, dp(8));
                libraryListContainer.addView(card, lp);
            } catch (Exception ignored) {}
        }
    }

    private void renderDirectory(File dir) {
        filesListContainer.removeAllViews();
        TextView pathHead = new TextView(this);
        pathHead.setText(dir.getAbsolutePath());
        pathHead.setTextColor(MUTED);
        pathHead.setTextSize(12);
        pathHead.setPadding(0, 0, 0, dp(8));
        filesListContainer.addView(pathHead);

        File[] items = dir.listFiles();
        if (items == null) {
            Button fixPerm = new Button(this);
            fixPerm.setText("Permission Needed — Tap to Allow All Files");
            fixPerm.setTextColor(Color.WHITE);
            fixPerm.setBackground(roundBg(ACCENT, 10));
            fixPerm.setOnClickListener(v -> openAllFilesAccess());
            filesListContainer.addView(fixPerm);
            return;
        }

        Arrays.sort(items, Comparator.comparing(File::isFile).thenComparing(f -> f.getName().toLowerCase()));
        for (File f : items) {
            String name = f.getName();
            boolean isVid = name.toLowerCase().matches(".*\\.(mp4|mkv|webm|avi|mov|ts|m4v)$");
            if (!f.isDirectory() && !isVid) continue;

            TextView row = new TextView(this);
            row.setText((f.isDirectory() ? "[DIR]  " : "[PLAY] ") + name);
            row.setTextColor(f.isDirectory() ? ACCENT : Color.WHITE);
            row.setTextSize(14);
            row.setBackground(roundBg(CARD, 10));
            row.setPadding(dp(12), dp(12), dp(12), dp(12));
            row.setOnClickListener(v -> {
                if (f.isDirectory()) {
                    currentBrowseDir = f;
                    renderDirectory(f);
                } else {
                    playVideo(f.getAbsolutePath(), 0);
                }
            });
            LinearLayout.LayoutParams lp = new LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT);
            lp.setMargins(0, 0, 0, dp(6));
            filesListContainer.addView(row, lp);
        }
    }

    private void playVideo(String path, long resumeMs) {
        currentVideoPath = path;
        pendingSeekMs = resumeMs;
        playerTitleText.setText(new File(path).getName());
        loadMatchingSrt(new File(path));
        switchTab(1);

        if (surfaceReady) {
            startMediaPlayer();
        }
    }

    private void startMediaPlayer() {
        if (currentVideoPath.isEmpty() || !surfaceReady) return;
        try {
            if (mediaPlayer != null) {
                mediaPlayer.reset();
            } else {
                mediaPlayer = new MediaPlayer();
            }
            mediaPlayer.setDisplay(surfaceHolder);
            mediaPlayer.setDataSource(currentVideoPath);
            mediaPlayer.setOnPreparedListener(mp -> {
                seekBar.setMax(mp.getDuration());
                if (pendingSeekMs > 0 && pendingSeekMs < mp.getDuration()) {
                    mp.seekTo((int) pendingSeekMs);
                }
                mp.start();
                playPauseBtn.setText("Pause");
            });
            mediaPlayer.prepareAsync();
        } catch (Exception e) {
            Toast.makeText(this, "Playback error: " + e.getMessage(), Toast.LENGTH_LONG).show();
        }
    }

    private void loadMatchingSrt(File videoFile) {
        srtCues.clear();
        String base = videoFile.getAbsolutePath().replaceAll("\\.[^.]+$", "");
        File srt = new File(base + ".en.srt");
        if (!srt.exists()) srt = new File(base + ".srt");
        if (!srt.exists()) return;

        try (BufferedReader br = new BufferedReader(new FileReader(srt))) {
            String line;
            long start = 0, end = 0;
            StringBuilder text = new StringBuilder();
            while ((line = br.readLine()) != null) {
                line = line.trim();
                if (line.contains("-->")) {
                    String[] parts = line.split("-->");
                    start = parseSrtTime(parts[0]);
                    end = parseSrtTime(parts[1]);
                    text.setLength(0);
                } else if (line.isEmpty()) {
                    if (text.length() > 0) {
                        srtCues.add(new SrtCue(start, end, text.toString().trim()));
                        text.setLength(0);
                    }
                } else if (!line.matches("^\\d+$")) {
                    if (text.length() > 0) text.append("\n");
                    text.append(line);
                }
            }
        } catch (Exception ignored) {}
    }

    private long parseSrtTime(String s) {
        try {
            String[] p = s.trim().replace(',', '.').split(":");
            long h = Long.parseLong(p[0]);
            long m = Long.parseLong(p[1]);
            double sec = Double.parseDouble(p[2]);
            return (long) ((h * 3600 + m * 60 + sec) * 1000);
        } catch (Exception e) {
            return 0;
        }
    }

    private void startTicker() {
        handler.postDelayed(new Runnable() {
            @Override
            public void run() {
                if (mediaPlayer != null && mediaPlayer.isPlaying()) {
                    int pos = mediaPlayer.getCurrentPosition();
                    int dur = mediaPlayer.getDuration();
                    seekBar.setProgress(pos);
                    timeText.setText(formatMs(pos) + " / " + formatMs(dur));

                    // Update Subtitle Overlay
                    String activeSub = null;
                    for (SrtCue c : srtCues) {
                        if (pos >= c.startMs && pos <= c.endMs) {
                            activeSub = c.text;
                            break;
                        }
                    }
                    if (activeSub != null) {
                        subtitleOverlayText.setText(activeSub);
                        subtitleOverlayText.setVisibility(View.VISIBLE);
                    } else {
                        subtitleOverlayText.setVisibility(View.GONE);
                    }

                    // Persist progress to Rust store every 5s
                    long sec = pos / 5000;
                    if (sec > lastSaveSec && !currentVideoPath.isEmpty()) {
                        lastSaveSec = sec;
                        RustBridge.recordProgress(dbPath, currentVideoPath, pos, dur, System.currentTimeMillis() / 1000);
                    }
                }
                handler.postDelayed(this, 250);
            }
        }, 250);
    }

    private String formatMs(int ms) {
        int s = Math.max(0, ms / 1000);
        if (s >= 3600) return String.format("%d:%02d:%02d", s / 3600, (s / 60) % 60, s % 60);
        return String.format("%02d:%02d", s / 60, s % 60);
    }

    @Override
    public void surfaceCreated(SurfaceHolder holder) {
        surfaceReady = true;
        if (!currentVideoPath.isEmpty()) startMediaPlayer();
    }

    @Override
    public void surfaceChanged(SurfaceHolder holder, int format, int width, int height) {}

    @Override
    public void surfaceDestroyed(SurfaceHolder holder) {
        surfaceReady = false;
        if (mediaPlayer != null) mediaPlayer.pause();
    }

    @Override
    protected void onDestroy() {
        super.onDestroy();
        if (mediaPlayer != null) {
            mediaPlayer.release();
            mediaPlayer = null;
        }
    }
}
