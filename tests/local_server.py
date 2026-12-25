"""Tijdelijke, trage loopbackbron voor de echte vensterproef."""
from http.server import BaseHTTPRequestHandler,ThreadingHTTPServer
import sys,time
from pathlib import Path
from urllib.parse import urlsplit
root = Path(sys.argv[1])
class Server(BaseHTTPRequestHandler):
    def log_message(self,*args): pass
    def do_GET(self):
        name=urlsplit(self.path).path
        if name not in ['/clip.mp4','/test.mpd','/hq.mp4','/hd.mp4','/toon.m4a','/stil.mp4','/verticaal.mp4','/ongeldig.mp4']:
            return self.send_error(404)
        data=(root/name[1:]).read_bytes()
        self.send_response(200)
        self.send_header('Content-type','application/dash+xml' if name.endswith('.mpd') else 'audio/mp4' if name.endswith('.m4a') else 'video/mp4')
        self.send_header('Content-Length',str(len(data)))
        self.end_headers()
        if self.command=='HEAD': return
        try:
            for i in range(0,len(data),8192):
                self.wfile.write(data[i:i+8192])
                if name=='/clip.mp4':time.sleep(0.16)
        except (ConnectionAbortedError,ConnectionResetError,BrokenPipeError):
            pass
    do_HEAD=do_GET
with ThreadingHTTPServer(('127.0.0.1',0),Server) as server:
    (root/'url.txt').write_text('http://127.0.0.1:%s/clip.mp4?x=1&y=2'%server.server_port)
    server.serve_forever()
