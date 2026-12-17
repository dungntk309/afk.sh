"""Short-lived, single-use handoff to an explicitly chosen mobile deployment."""

import base64
import hashlib
import json
import secrets
from urllib.parse import urlsplit


def issue(remote, site=""):
    if site:
        parts = urlsplit(site)
        if (
            parts.scheme != "https"
            or not parts.hostname
            or parts.username
            or parts.fragment
            or parts.query
        ):
            raise ValueError("Cần URL HTTPS của bản web tin cậy, không có query hoặc fragment")
    ticket = secrets.token_hex(32)
    pad = secrets.token_hex(32)
    # Only the QR carries the independent, uniformly random one-time pad.
    masked = f"{int(remote.secret, 16) ^ int(pad, 16):064x}"
    remote.request(
        "afk_issue",
        {
            "pairing": remote.secret,
            "ticket_hash": hashlib.sha256(ticket.encode()).hexdigest(),
            "masked": masked,
        },
    )
    project = urlsplit(remote.url).hostname.split(".")[0]
    data = json.dumps([project, remote.key, ticket, pad], separators=(",", ":"))
    code = base64.b64encode(data.encode()).decode()
    return site.rstrip("/") + "/#pair=" + code if site else code


def display(remote, site):
    link = issue(remote, site)
    print("Mã riêng tư • dùng một lần trong 3 phút • không chia sẻ hoặc chụp màn hình")
    print(link)
    try:
        import qrcode
    except ImportError:
        print("Dán mã vào Cloud trên điện thoại. Cài thêm qrcode để hiện QR.")
        return
    qr = qrcode.QRCode(border=4, error_correction=qrcode.constants.ERROR_CORRECT_L)
    qr.add_data(link)
    qr.print_ascii(invert=True)
