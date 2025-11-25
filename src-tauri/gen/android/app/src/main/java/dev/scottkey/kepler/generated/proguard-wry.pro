# THIS FILE IS AUTO-GENERATED. DO NOT MODIFY!!

# Copyright 2020-2023 Tauri Programme within The Commons Conservancy
# SPDX-License-Identifier: Apache-2.0
# SPDX-License-Identifier: MIT

-keep class dev.scottkey.kepler.* {
  native <methods>;
}

-keep class dev.scottkey.kepler.WryActivity {
  public <init>(...);

  void setWebView(dev.scottkey.kepler.RustWebView);
  java.lang.Class getAppClass(...);
  java.lang.String getVersion();
}

-keep class dev.scottkey.kepler.Ipc {
  public <init>(...);

  @android.webkit.JavascriptInterface public <methods>;
}

-keep class dev.scottkey.kepler.RustWebView {
  public <init>(...);

  void loadUrlMainThread(...);
  void loadHTMLMainThread(...);
  void evalScript(...);
}

-keep class dev.scottkey.kepler.RustWebChromeClient,dev.scottkey.kepler.RustWebViewClient {
  public <init>(...);
}
