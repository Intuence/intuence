#!/usr/bin/env python3
"""The one way from Debian's step of B3 to deb.debian.org (QA's test B3; TASKS item 425). A DRAFT.

apt asks this program, on this machine's own loopback address, and this program asks the server:

- one request at a time, and never a second one before the first has its whole answer;
- each as apt wrote it, under apt's own name, and for Debian's packages on that one server alone;
- until the first answer that is not the file. After a refusal, a redirection, a limit or a cut answer it asks nothing
  more, whatever apt still wants, and says why in its record. apt by itself would go on with its other files.

It reads and changes nothing of what comes. Whether the files are Debian's is apt's to check, by Debian's signature.

    one-at-a-time.py serve RECORD PORT    until it is ended; writes its port into the file PORT
    one-at-a-time.py self-test            its own controls, against a made-up server on this machine
"""

import http.client
import http.server
import socketserver
import sys
import threading
import time
from urllib.parse import urlsplit

SERVER = "deb.debian.org"
FOLDER = "/debian/"
# How apt names itself. Anything else that comes here is refused.
NAME = "Debian APT-HTTP/"
# The file, a part of it that was missing, and "you have it already".
GOOD = (200, 206, 304)
TO_SERVER = ("User-Agent", "Accept", "Cache-Control", "Range", "If-Range", "If-Modified-Since")
TO_APT = ("Content-Type", "Content-Length", "Content-Range", "Accept-Ranges", "Last-Modified", "ETag", "Date")


class Door(socketserver.TCPServer):
    """It takes one connection at a time, and each connection has one request."""

    allow_reuse_address = True

    def __init__(self, record, upstream=(SERVER, 80)):
        super().__init__(("127.0.0.1", 0), Request)
        self.record = record
        self.upstream = upstream
        self.closed = False

    def say(self, line):
        self.record.write(line + "\n")
        self.record.flush()

    def close_for(self, why):
        self.closed = True
        self.say("CLOSED: " + why)


class Request(http.server.BaseHTTPRequestHandler):
    """One request of apt's. HTTP/1.0, so the connection ends with the answer."""

    timeout = 60

    def log_message(self, *_):
        pass

    def not_ours(self):
        """Why this request may not go out, or None."""
        address = urlsplit(self.path)
        if (address.scheme, address.netloc) != ("http", SERVER):
            return "a request for another server than " + SERVER
        if not address.path.startswith(FOLDER) or address.query or "/../" in address.path:
            return "a request outside " + FOLDER
        if not self.headers.get("User-Agent", "").startswith(NAME):
            return "a request that is not apt's own"
        return None

    def do_GET(self):
        door = self.server
        if not door.closed:
            why = self.not_ours()
            if why is not None:
                door.close_for(why)
        if door.closed:
            self.send_error(503)
            return
        path = urlsplit(self.path).path
        connection = http.client.HTTPConnection(*door.upstream, timeout=120)
        try:
            self.pass_on(connection, path)
        except (OSError, http.client.HTTPException) as error:
            door.close_for("no whole answer for {}: {}".format(path, type(error).__name__))
        finally:
            connection.close()

    def pass_on(self, connection, path):
        connection.putrequest("GET", path, skip_host=True, skip_accept_encoding=True)
        connection.putheader("Host", SERVER)
        for name in TO_SERVER:
            if self.headers.get(name) is not None:
                connection.putheader(name, self.headers[name])
        connection.putheader("Connection", "close")
        connection.endheaders()
        answer = connection.getresponse()
        if answer.status not in GOOD:
            self.server.close_for("the server answered {} for {}".format(answer.status, path))
            self.send_error(503)
            return
        self.send_response_only(answer.status)
        for name in TO_APT:
            if answer.getheader(name) is not None:
                self.send_header(name, answer.getheader(name))
        self.end_headers()
        length = 0
        while True:
            part = answer.read(1 << 16)
            if not part:
                break
            length += len(part)
            self.wfile.write(part)
        said = answer.getheader("Content-Length")
        if answer.status != 304 and said is not None and int(said) != length:
            self.server.close_for("{} of {} bytes came for {}".format(length, said, path))
            return
        self.server.say("{} {} {}".format(answer.status, length, path))

    def do_POST(self):
        self.server.close_for("a request that is no GET")
        self.send_error(503)

    do_HEAD = do_PUT = do_CONNECT = do_POST


def serve(record, port):
    with open(record, "x", encoding="ascii", errors="backslashreplace") as lines, Door(lines) as door:
        with open(port, "x", encoding="ascii") as file:
            file.write("{}\n".format(door.server_address[1]))
        door.serve_forever()


# The controls.


class Fake(socketserver.ThreadingMixIn, socketserver.TCPServer):
    """A made-up server that would answer many at once, and writes down what reached it."""

    allow_reuse_address = True
    daemon_threads = True

    def __init__(self):
        super().__init__(("127.0.0.1", 0), FakeRequest)
        self.lock = threading.Lock()
        self.asked = []
        self.now = 0
        self.most = 0


class FakeRequest(http.server.BaseHTTPRequestHandler):
    ANSWERS = {"/debian/refused": 403, "/debian/limit": 429, "/debian/none": 404, "/debian/moved": 302}

    def log_message(self, *_):
        pass

    def do_GET(self):
        fake = self.server
        with fake.lock:
            fake.asked.append((self.path, self.headers.get("User-Agent"), self.headers.get("Host")))
            fake.now += 1
            fake.most = max(fake.most, fake.now)
        time.sleep(0.05)
        self.send_response(self.ANSWERS.get(self.path, 200))
        if self.path == "/debian/moved":
            self.send_header("Location", "http://elsewhere.invalid/debian/good")
        self.send_header("Content-Length", "9" if self.path == "/debian/cut" else "4")
        self.end_headers()
        self.wfile.write(b"good")
        with fake.lock:
            fake.now -= 1


class Lines:
    """A record that is only memory."""

    def __init__(self):
        self.text = ""

    def write(self, text):
        self.text += text

    def flush(self):
        pass


def ask(port, address, name=NAME + "1.3 (test)", method="GET"):
    """A client's request at the door on `port`: the status and what came."""
    client = http.client.HTTPConnection("127.0.0.1", port, timeout=20)
    try:
        client.request(method, address, headers={"User-Agent": name})
        answer = client.getresponse()
        try:
            return answer.status, answer.read()
        except http.client.IncompleteRead as cut:
            return answer.status, cut.partial
    finally:
        client.close()


def must(held, what):
    if not held:
        sys.exit("one-at-a-time: the control failed: " + what)


def self_test():
    good = "http://" + SERVER + "/debian/good"
    count = 0

    def controls(steps):
        """`steps` with a door of its own and a made-up server, and then both are ended."""
        nonlocal count
        lines = Lines()
        with Fake() as fake, Door(lines, fake.server_address) as door:
            for server in (fake, door):
                threading.Thread(target=server.serve_forever, kwargs={"poll_interval": 0.02}, daemon=True).start()
            steps(fake, door.server_address[1], lines)
            door.shutdown()
            fake.shutdown()
        count += 1

    def passes(fake, port, lines):
        # Twice, since the first request's line is surely there only when the second one is taken.
        for _ in range(2):
            must(ask(port, good) == (200, b"good"), "a good file did not come")
        must(fake.asked == [("/debian/good", NAME + "1.3 (test)", SERVER)] * 2, "a request was not passed on as apt's")
        must(lines.text.startswith("200 4 /debian/good\n"), "the record does not say what came")

    controls(passes)

    def one_by_one(fake, port, lines):
        came = []
        clients = [threading.Thread(target=lambda: came.append(ask(port, good))) for _ in range(4)]
        for client in clients:
            client.start()
        for client in clients:
            client.join()
        must(came == [(200, b"good")] * 4 and len(fake.asked) == 4, "four requests at once did not all get their file")
        must(fake.most == 1, "{} requests were with the server at once".format(fake.most))

    controls(one_by_one)

    def ends_with(path):
        def steps(fake, port, lines):
            must(ask(port, good) == (200, b"good"), "the door was closed before " + path)
            ask(port, "http://" + SERVER + path)
            must(len(fake.asked) == 2, path + " did not reach the server")
            must(ask(port, good)[0] == 503, "the door is still open after " + path)
            must(len(fake.asked) == 2, "the server was asked again after " + path)
            must(lines.text.count("CLOSED: ") == 1 and path in lines.text, "the record does not name " + path)

        return steps

    for path in ("/debian/refused", "/debian/limit", "/debian/none", "/debian/moved", "/debian/cut"):
        controls(ends_with(path))

    def never(what, *request, **more):
        def steps(fake, port, lines):
            must(ask(port, *request, **more)[0] == 503, what + " was let through")
            must(ask(port, good)[0] == 503, "the door is still open after " + what)
            must(fake.asked == [], what + " reached the server")
            must(lines.text.count("CLOSED: ") == 1, "the record does not say why it closed after " + what)

        return steps

    controls(never("another server", "http://elsewhere.invalid/debian/good"))
    controls(never("another folder", "http://" + SERVER + "/other/good"))
    controls(never("another program's name", good, name="other/1.0"))
    controls(never("a request that is no GET", good, method="POST"))
    print("one-at-a-time: its {} controls hold".format(count))


def main(arguments):
    if arguments == ["self-test"]:
        self_test()
    elif len(arguments) == 3 and arguments[0] == "serve":
        serve(arguments[1], arguments[2])
    else:
        sys.exit("one-at-a-time: it takes self-test, or serve, a record and a file for its port")


if __name__ == "__main__":
    main(sys.argv[1:])
