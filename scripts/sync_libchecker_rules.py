#!/usr/bin/env python3
"""
同步并编译 LibChecker/LibChecker-Rules (Apache-2.0) 为 AppLook 离线压缩规则库。

用法:
  python3 scripts/sync_libchecker_rules.py [--local-dir /path/to/LibChecker-Rules]

默认从 GitHub 下载 v4 分支归档，提取全部 libraries/*.json 中的规则匹配器与中英文详情，
并生成 raw-DEFLATE 压缩文件到 crates/applook-core/assets/libchecker_rules.json.deflate。
"""

import argparse
import glob
import json
import os
import shutil
import subprocess
import sys
import tarfile
import tempfile
import zlib

REPO_ARCHIVE_URL = "https://github.com/LibChecker/LibChecker-Rules/archive/refs/heads/v4.tar.gz"


def clean_str(val) -> str:
    if not isinstance(val, str):
        return ""
    return val.strip()


def extract_locale_entry(data_list, preferred_locales):
    if not isinstance(data_list, list):
        return None
    by_locale = {}
    for item in data_list:
        if not isinstance(item, dict):
            continue
        loc = clean_str(item.get("locale"))
        payload = item.get("data")
        if loc and isinstance(payload, dict):
            by_locale[loc.lower()] = payload
    for loc in preferred_locales:
        if loc.lower() in by_locale:
            return by_locale[loc.lower()]
    return None


def build_bundle(repo_root: str, out_path: str):
    # 读取规则版本号
    version = 0
    counts_path = os.path.join(repo_root, "rule-counts.json")
    if os.path.exists(counts_path):
        with open(counts_path, encoding="utf-8") as f:
            counts = json.load(f)
            version = int(counts.get("rulesVersion", 0))

    lib_files = sorted(glob.glob(os.path.join(repo_root, "libraries", "*.json")))
    if not lib_files:
        raise RuntimeError(f"未在 {repo_root}/libraries 找到规则 JSON 文件")

    libraries = []
    matchers = []

    for path in lib_files:
        with open(path, encoding="utf-8") as f:
            obj = json.load(f)

        uuid = clean_str(obj.get("uuid"))
        data_list = obj.get("data") or []
        zh = extract_locale_entry(data_list, ["zh-Hans", "zh-CN", "zh"])
        en = extract_locale_entry(data_list, ["en", "en-US"])

        # 合并中英文元数据，优先取非空字段
        primary = zh or en or {}
        secondary = en or zh or {}

        label = clean_str(primary.get("label")) or clean_str(secondary.get("label"))
        team = clean_str(primary.get("dev_team")) or clean_str(secondary.get("dev_team"))
        url = clean_str(primary.get("source_link")) or clean_str(secondary.get("source_link"))
        desc_zh = clean_str((zh or {}).get("description"))
        desc_en = clean_str((en or {}).get("description"))
        raw_contribs = primary.get("rule_contributors") or secondary.get("rule_contributors") or []
        contributors = [clean_str(c) for c in raw_contribs if clean_str(c)]

        # 仅保留真实匹配器，按 priority 排序
        raw_matchers = obj.get("matchers") or []
        if not raw_matchers:
            continue

        # 如果该库完全没有顶层 label，用第一个 matcher 的 label 补齐
        if not label:
            for m in raw_matchers:
                ml = clean_str(m.get("label"))
                if ml:
                    label = ml
                    break

        lib_idx = len(libraries)
        lib_rec = {
            "id": uuid or f"lcr-{lib_idx}",
            "label": label,
        }
        if team:
            lib_rec["team"] = team
        if desc_zh:
            lib_rec["desc_zh"] = desc_zh
        if desc_en and desc_en != desc_zh:
            lib_rec["desc_en"] = desc_en
        if url:
            lib_rec["url"] = url
        if contributors:
            lib_rec["contributors"] = contributors[:6]
        libraries.append(lib_rec)

        for m in raw_matchers:
            mtype = m.get("type")
            mname = clean_str(m.get("name"))
            mmode = clean_str(m.get("mode"))
            mlabel = clean_str(m.get("label"))
            mprio = int(m.get("priority", 0))
            if mtype is None or not mname:
                continue
            # 只保留 AppLook 会用到的类型：0=native, 1=service, 2=activity, 3=receiver, 4=provider, 5=dex, 6=static, 9=action
            if mtype not in (0, 1, 2, 3, 4, 5, 6, 9):
                continue
            mode_code = 1 if mmode == "regex" else 0
            rec = {
                "t": int(mtype),
                "m": mode_code,
                "n": mname,
                "lib": lib_idx,
                "p": mprio,
            }
            if mlabel and mlabel != label:
                rec["l"] = mlabel
            matchers.append(rec)

    # 按 priority 稳定排序，确保正则匹配优先级与上游一致
    matchers.sort(key=lambda x: (x["t"], x["p"], x["n"]))
    # 移除运行期不需要的 p 字段以进一步减小体积
    for rec in matchers:
        rec.pop("p", None)

    bundle = {
        "version": version,
        "source": "LibChecker/LibChecker-Rules (v4)",
        "libraries": libraries,
        "matchers": matchers,
    }

    raw_bytes = json.dumps(bundle, ensure_ascii=False, separators=(",", ":")).encode("utf-8")
    # 使用 raw DEFLATE（wbits=-15）便于 Rust flate2::read::DeflateDecoder 零开销解压
    compressor = zlib.compressobj(level=9, method=zlib.DEFLATED, wbits=-15)
    compressed = compressor.compress(raw_bytes) + compressor.flush()

    os.makedirs(os.path.dirname(out_path), exist_ok=True)
    with open(out_path, "wb") as f:
        f.write(compressed)

    exact_cnt = sum(1 for m in matchers if m["m"] == 0)
    regex_cnt = sum(1 for m in matchers if m["m"] == 1)
    print(f"同步完成: LibChecker-Rules v{version}")
    print(f"  唯一库详情: {len(libraries)} 条")
    print(f"  规则匹配器: {len(matchers)} 条 (精确={exact_cnt}, 正则={regex_cnt})")
    print(f"  原始 JSON : {len(raw_bytes) / 1024:.1f} KB")
    print(f"  压缩后体积: {len(compressed) / 1024:.1f} KB -> {out_path}")


def main():
    parser = argparse.ArgumentParser(description="同步并打包 LibChecker-Rules 离线规则库")
    parser.add_argument("--local-dir", help="本地已解压的 LibChecker-Rules 仓库路径")
    parser.add_argument(
        "--out",
        default=os.path.join(
            os.path.dirname(os.path.dirname(os.path.abspath(__file__))),
            "crates",
            "applook-core",
            "assets",
            "libchecker_rules.json.deflate",
        ),
        help="输出压缩规则文件路径",
    )
    args = parser.parse_args()

    if args.local_dir:
        build_bundle(args.local_dir, args.out)
        return

    tmp = tempfile.mkdtemp(prefix="applook_lcr_")
    try:
        tar_path = os.path.join(tmp, "v4.tar.gz")
        print(f"正在下载 {REPO_ARCHIVE_URL} ...")
        subprocess.run(
            ["curl", "-fsSL", "--connect-timeout", "15", "--max-time", "120", "-o", tar_path, REPO_ARCHIVE_URL],
            check=True,
        )
        with tarfile.open(tar_path, "r:gz") as tf:
            tf.extractall(tmp)
        dirs = [os.path.join(tmp, d) for d in os.listdir(tmp) if os.path.isdir(os.path.join(tmp, d))]
        if not dirs:
            raise RuntimeError("归档解压失败，未找到仓库目录")
        build_bundle(dirs[0], args.out)
    finally:
        shutil.rmtree(tmp, ignore_errors=True)


if __name__ == "__main__":
    main()
