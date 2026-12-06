load("@rules_pkg//pkg:mappings.bzl", "pkg_files", "strip_prefix")
load("@rules_pkg//pkg:tar.bzl", "pkg_tar")

# Autopong: a grid of Pong games that play themselves, a screensaver. The game
# is the crate at app/; this file is what a person runs.
package(default_visibility = ["//visibility:private"])

# Desktop binary: bazel run //:desktop
alias(
    name = "desktop",
    actual = "//app:autopong_bin",
)

# Everything a static web server needs, at the layout index.html expects.
pkg_files(
    name = "web_root_files",
    srcs = [
        "//app:wasm",
        "//app:web_srcs",
    ],
    strip_prefix = strip_prefix.files_only(),
)

pkg_files(
    name = "web_icon_files",
    srcs = ["//app:web_icons"],
    prefix = "assets",
    strip_prefix = strip_prefix.files_only(),
)

pkg_tar(
    name = "web_dist",
    srcs = [
        ":web_icon_files",
        ":web_root_files",
    ],
    mode = "0644",
)
