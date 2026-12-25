"""The calls to the development Mac's own font engine (TASKS item 447, step 6).

These are the only lines that call it. Every function is declared in a public
header of macOS's SDK, named beside it, and nothing else of the engine is used.

- The font is opened from its file, by its path, and registered nowhere. The
  header of CTFontManagerCreateFontDescriptorsFromURL says that what it gives
  can't be found by matching, so no other program gets this font by its name.
- Loading this module calls nothing. `Engine(path, size)` does.
- Nothing is printed, written or kept here. The answers go to the caller.
- `Engine` opens whatever file it is given. So only engine_compare.py calls it,
  after it has checked the file's SHA-256: no unknown font is ever handed to the
  Mac's engine.

It is used by hand alone: by no CI job, no gate and no cargo step. Nothing ships
it. No other script of this folder needs it but engine_compare.py and its tests.
If TASKS item 447's note in ADR-0024 is taken back, the three go with it.
"""

import ctypes
from collections import Counter
from ctypes import POINTER, c_bool, c_char_p, c_double, c_int32, c_long, c_ubyte, c_uint16, c_uint32
from ctypes import c_void_p

FOLDER = "/System/Library/Frameworks"
HORIZONTAL = 1  # kCTFontOrientationHorizontal, CTFontDescriptor.h
WHOLE_NUMBER = 3  # kCFNumberSInt32Type, CFNumber.h
POINTS = (1, 1, 2, 3, 0)  # of each kind of element, CGPath.h: to, line, curve, longer curve, end


class Pair(ctypes.Structure):
    """CGPoint and CGSize, CFCGTypes.h: two numbers, across and up."""

    _fields_ = [("x", c_double), ("y", c_double)]


class Range(ctypes.Structure):
    """CFRange, CFBase.h."""

    _fields_ = [("location", c_long), ("length", c_long)]


class Element(ctypes.Structure):
    """CGPathElement, CGPath.h."""

    _fields_ = [("type", c_int32), ("points", POINTER(Pair))]


Applier = ctypes.CFUNCTYPE(None, c_void_p, POINTER(Element))  # CGPathApplierFunction, CGPath.h

# Name: (what it gives, what it takes ...). An object is a c_void_p.
CALLS = {
    "CoreFoundation": {
        "CFRelease": (None, c_void_p),  # CFBase.h
        "CFEqual": (c_ubyte, c_void_p, c_void_p),
        "CFArrayGetCount": (c_long, c_void_p),  # CFArray.h
        "CFArrayGetValueAtIndex": (c_void_p, c_void_p, c_long),
        "CFDataGetLength": (c_long, c_void_p),  # CFData.h
        "CFDataGetBytePtr": (c_void_p, c_void_p),
        "CFDictionaryCreate": (  # CFDictionary.h
            *(c_void_p, c_void_p, POINTER(c_void_p), POINTER(c_void_p)),
            *(c_long, c_void_p, c_void_p),
        ),
        "CFDictionaryGetValue": (c_void_p, c_void_p, c_void_p),
        "CFNumberCreate": (c_void_p, c_void_p, c_long, c_void_p),  # CFNumber.h
        "CFStringCreateWithCharacters": (c_void_p, c_void_p, c_char_p, c_long),  # CFString.h
        # CFAttributedString.h
        "CFAttributedStringCreate": (c_void_p, c_void_p, c_void_p, c_void_p),
        # CFURL.h
        "CFURLCreateFromFileSystemRepresentation": (c_void_p, c_void_p, c_char_p, c_long, c_ubyte),
        "CFURLGetFileSystemRepresentation": (c_ubyte, c_void_p, c_ubyte, c_char_p, c_long),
    },
    "CoreText": {
        "CTFontManagerCreateFontDescriptorsFromURL": (c_void_p, c_void_p),  # CTFontManager.h
        "CTFontCreateWithFontDescriptor": (c_void_p, c_void_p, c_double, c_void_p),  # CTFont.h
        "CTFontCopyAttribute": (c_void_p, c_void_p, c_void_p),
        "CTFontCopyTable": (c_void_p, c_void_p, c_uint32, c_uint32),
        "CTFontGetSize": (c_double, c_void_p),
        "CTFontGetUnitsPerEm": (c_uint32, c_void_p),
        "CTFontGetAscent": (c_double, c_void_p),
        "CTFontGetDescent": (c_double, c_void_p),
        "CTFontGetLeading": (c_double, c_void_p),
        "CTFontGetGlyphsForCharacters": (c_bool, c_void_p, c_char_p, POINTER(c_uint16), c_long),
        "CTFontGetAdvancesForGlyphs": (
            *(c_double, c_void_p, c_uint32, POINTER(c_uint16)),
            *(POINTER(Pair), c_long),
        ),
        "CTFontCreatePathForGlyph": (c_void_p, c_void_p, c_uint16, c_void_p),
        "CTLineCreateWithAttributedString": (c_void_p, c_void_p),  # CTLine.h
        "CTLineGetGlyphRuns": (c_void_p, c_void_p),
        "CTLineGetTypographicBounds": (c_double, c_void_p, c_void_p, c_void_p, c_void_p),
        "CTRunGetAttributes": (c_void_p, c_void_p),  # CTRun.h
        "CTRunGetGlyphCount": (c_long, c_void_p),
        "CTRunGetGlyphs": (None, c_void_p, Range, POINTER(c_uint16)),
        "CTRunGetPositions": (None, c_void_p, Range, POINTER(Pair)),
    },
    "CoreGraphics": {
        "CGPathApply": (None, c_void_p, c_void_p, Applier),  # CGPath.h
        "CGPathRelease": (None, c_void_p),
    },
}


class EngineError(Exception):
    """The engine gave nothing where it has to give something."""


def opened(framework):
    """A framework, with the types of each function that is called."""
    library = ctypes.CDLL(f"{FOLDER}/{framework}.framework/{framework}")
    for name, (gives, *takes) in CALLS[framework].items():
        function = getattr(library, name)
        function.restype, function.argtypes = gives, takes
    return library


def there(what, name):
    if not what:
        raise EngineError(f"{name} gave nothing")
    return what


class Engine:
    """One font file, opened at one size."""

    def __init__(self, path, size):
        self.base, self.text, self.graphics = (opened(name) for name in CALLS)
        where = str(path).encode()
        url = self.base.CFURLCreateFromFileSystemRepresentation(None, where, len(where), 0)
        found = self.text.CTFontManagerCreateFontDescriptorsFromURL(there(url, "the path"))
        self.base.CFRelease(url)
        count = self.base.CFArrayGetCount(there(found, "the file"))
        if count != 1:
            raise EngineError(f"the file holds {count} fonts")
        first = self.base.CFArrayGetValueAtIndex(found, 0)
        font = self.text.CTFontCreateWithFontDescriptor(first, float(size), None)
        self.font = there(font, "the font")
        self.base.CFRelease(found)
        self.size, self.head = float(size), there(self.table("head"), "the table `head`")
        self.pieces = Counter()  # the pieces of text, by the font that they were in
        self.name_of_font = self.constant("kCTFontAttributeName")
        self.attributes = self.for_text()

    def constant(self, name):
        """A string that a header declares."""
        return there(c_void_p.in_dll(self.text, name).value, name)

    def for_text(self):
        """This font, and no ligatures but the essential ones (CTStringAttributes.h)."""
        none = c_int32(0)
        number = self.base.CFNumberCreate(None, WHOLE_NUMBER, ctypes.byref(none))
        names = (c_void_p * 2)(self.name_of_font, self.constant("kCTLigatureAttributeName"))
        values = (c_void_p * 2)(self.font, there(number, "a number"))
        holds = (
            ctypes.addressof(c_ubyte.in_dll(self.base, f"kCFTypeDictionary{which}CallBacks"))
            for which in ("Key", "Value")
        )
        found = self.base.CFDictionaryCreate(None, names, values, 2, *holds)
        self.base.CFRelease(number)
        return there(found, "the attributes")

    def close(self):
        self.base.CFRelease(self.attributes)
        self.base.CFRelease(self.font)

    # ------------------------------------------------------ is it this very file?

    def path(self):
        """The file that the font comes from, or None."""
        url = self.text.CTFontCopyAttribute(self.font, self.constant("kCTFontURLAttribute"))
        if not url:
            return None
        found = ctypes.create_string_buffer(4096)
        fits = self.base.CFURLGetFileSystemRepresentation(url, 1, found, len(found))
        self.base.CFRelease(url)
        return found.value.decode() if fits else None

    def strange(self, font):
        """Why a piece of a line isn't in this font at this size, or None.

        The engine may name a copy of the font, so the file decides and not the object: the table
        `head` holds a checksum of the whole file.
        """
        why = None
        if not font:
            why = "no font named"
        elif self.table("head", font) != self.head:
            why = "another font"
        elif self.text.CTFontGetSize(font) != self.size:
            why = "another size"
        same = why is None and self.base.CFEqual(font, self.font)
        self.pieces[why or ("the opened font" if same else "a copy of the same file")] += 1
        return why

    def table(self, name, font=None):
        """The bytes of a table, by its four letters, or None."""
        four = int.from_bytes(name.encode("ascii"), "big")
        data = self.text.CTFontCopyTable(font or self.font, four, 0)
        if not data:
            return None
        found = ctypes.string_at(self.base.CFDataGetBytePtr(data), self.base.CFDataGetLength(data))
        self.base.CFRelease(data)
        return found

    # ---------------------------------------------------------------- the answers

    def units(self):
        return self.text.CTFontGetUnitsPerEm(self.font)

    def heights(self):
        """Above the line, below it, and the gap."""
        ask = self.text
        asked = ask.CTFontGetAscent, ask.CTFontGetDescent, ask.CTFontGetLeading
        return tuple(one(self.font) for one in asked)

    def drawings(self, characters):
        """The number of each character's drawing, 0 where it has none."""
        text = "".join(chr(one) for one in characters).encode("utf-16-le")
        found = (c_uint16 * (len(text) // 2))()
        self.text.CTFontGetGlyphsForCharacters(self.font, text, found, len(found))
        numbers, at = [], 0
        for one in characters:  # one above U+FFFF takes two places, and its number is in the first
            numbers.append(found[at])
            at += 1 if one < 0x10000 else 2
        return numbers

    def widths(self, drawings):
        asked = (c_uint16 * len(drawings))(*drawings)
        found = (Pair * len(drawings))()
        self.text.CTFontGetAdvancesForGlyphs(self.font, HORIZONTAL, asked, found, len(drawings))
        return [one.x for one in found]

    def outline(self, drawing):
        """The outline's elements, each with its kind and its points. Empty where there is none."""
        path = self.text.CTFontCreatePathForGlyph(self.font, drawing, None)
        if not path:
            return []
        elements = []

        def take(_, element):
            kind = element[0].type
            count = POINTS[kind] if 0 <= kind < len(POINTS) else 0
            points = [(element[0].points[n].x, element[0].points[n].y) for n in range(count)]
            elements.append((kind, points))

        self.graphics.CGPathApply(path, None, Applier(take))
        self.graphics.CGPathRelease(path)
        return elements

    def line(self, characters):
        """One line of text: its drawings, their places, its width. Or why it isn't in this font."""
        text = "".join(chr(one) for one in characters).encode("utf-16-le")
        letters = self.base.CFStringCreateWithCharacters(None, text, len(text) // 2)
        words = self.base.CFAttributedStringCreate(None, there(letters, "a text"), self.attributes)
        line = self.text.CTLineCreateWithAttributedString(there(words, "a text with its font"))
        self.base.CFRelease(letters)
        self.base.CFRelease(words)
        runs = self.text.CTLineGetGlyphRuns(there(line, "a line"))
        drawings, places, strange = [], [], None
        for number in range(self.base.CFArrayGetCount(runs)):
            run = self.base.CFArrayGetValueAtIndex(runs, number)
            attributes = self.text.CTRunGetAttributes(run)
            font = self.base.CFDictionaryGetValue(attributes, self.name_of_font)
            strange = self.strange(font) or strange
            count = self.text.CTRunGetGlyphCount(run)
            numbers, points = (c_uint16 * count)(), (Pair * count)()
            self.text.CTRunGetGlyphs(run, Range(0, count), numbers)
            self.text.CTRunGetPositions(run, Range(0, count), points)
            drawings += numbers
            places += [(one.x, one.y) for one in points]
        width = self.text.CTLineGetTypographicBounds(line, None, None, None)
        self.base.CFRelease(line)
        return strange or (drawings, places, width)
