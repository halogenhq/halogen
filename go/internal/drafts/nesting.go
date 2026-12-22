package drafts

import (
	"errors"
	"math"
	"slices"
	"unicode/utf16"

	"github.com/reearth/ygo/encoding"
)

// As the editor's documents, whose sanitizer drops what is deeper.
const maxDepth = 100

// IsBounded reports whether update, one of Yjs's or a draft's state, reads
// and nests its elements at most 100 deep, which every reader of the document
// can walk. The blocks of an update name their parents by ID, so it reads
// them all, then follows the parents in a loop.
func IsBounded(update []byte) bool {
	read, err := readBlocks(update)

	return err == nil && read.areBounded()
}

type blockID struct{ client, clock uint64 }

type block struct {
	clock, end uint64
	// The blocks that place it: its parent, or the neighbors whose parent it has.
	parent  *blockID
	origins [2]*blockID
	isRoot  bool
	// Alone in what nests: a text's characters and an element's attributes are blocks too.
	isType bool
}

type blocks struct {
	all []block
	// The range of a client's blocks, which lie together, by their clocks.
	clients map[uint64][2]int
}

var errUnread = errors.New("the update doesn't read")

func readBlocks(update []byte) (*blocks, error) {
	d := &reader{Decoder: encoding.NewDecoder(update)}
	read := &blocks{clients: map[uint64][2]int{}}
	for range d.uint() {
		count, client, clock := d.uint(), d.uint(), d.uint()
		start := len(read.all)
		for range count {
			next, length, nests := d.block()
			if d.err != nil {
				return nil, d.err
			}
			if length > math.MaxUint32 || clock > math.MaxUint32 {
				return nil, errUnread
			}
			next.clock, next.end = clock, clock+length
			if nests && length > 0 {
				read.all = append(read.all, next)
			}
			clock = next.end
		}
		if _, ok := read.clients[client]; ok || d.err != nil {
			return nil, errUnread
		}
		read.clients[client] = [2]int{start, len(read.all)}
	}

	return read, d.err
}

func (b *blocks) find(id *blockID) (int, bool) {
	if id == nil {
		return 0, false
	}
	of := b.clients[id.client]
	at, _ := slices.BinarySearchFunc(b.all[of[0]:of[1]], id.clock, func(block block, clock uint64) int {
		if block.end <= clock {
			return -1
		}
		return 1
	})
	at += of[0]

	return at, at < of[1] && b.all[at].clock <= id.clock
}

const (
	unknown = 0
	pending = -1
)

// A block whose parent isn't here counts from the root: the draft is read again once the parent is merged in.
func (b *blocks) areBounded() bool {
	depths := make([]int, len(b.all))
	var stack []int
	for first := range b.all {
		stack = append(stack, first)
		for len(stack) > 0 {
			at := stack[len(stack)-1]
			if depths[at] > 0 {
				stack = stack[:len(stack)-1]
				continue
			}
			placed := b.all[at]
			from, levels := []*blockID{placed.parent}, 1
			if placed.parent == nil && !placed.isRoot {
				from, levels = placed.origins[:], 0
			}
			waits, deepest := false, 0
			for _, id := range from {
				on, ok := b.find(id)
				switch {
				case !ok:
				case depths[on] == pending:
					return false
				case depths[on] == unknown:
					stack, waits = append(stack, on), true
				default:
					deepest = max(deepest, depths[on])
				}
			}
			if waits {
				depths[at] = pending
				continue
			}
			depths[at] = max(deepest+levels, 1)
			if placed.isType && depths[at] > maxDepth {
				return false
			}
			stack = stack[:len(stack)-1]
		}
	}

	return true
}

// A reader reads the blocks as Yjs's first encoding writes them, until its first error.
type reader struct {
	*encoding.Decoder
	err error
}

func reads[T any](r *reader, read func() (T, error)) T {
	var value T
	if r.err == nil {
		value, r.err = read()
	}

	return value
}

func (r *reader) uint() uint64   { return reads(r, r.ReadVarUint) }
func (r *reader) byte() byte     { return reads(r, r.ReadUint8) }
func (r *reader) string() string { return reads(r, r.ReadVarString) }

func (r *reader) id() *blockID { return &blockID{r.uint(), r.uint()} }

// block returns the next block with its length, and whether it has a place in the document.
func (r *reader) block() (read block, length uint64, nests bool) {
	info := r.byte()
	kind := info & 0x1f
	// What was collected, or what the sender skips.
	if kind == 0 || kind == 10 {
		return block{}, r.uint(), false
	}
	if info&0x80 != 0 {
		read.origins[0] = r.id()
	}
	if info&0x40 != 0 {
		read.origins[1] = r.id()
	}
	if info&0xc0 == 0 {
		if read.isRoot = r.uint() == 1; read.isRoot {
			r.string()
		} else {
			read.parent = r.id()
		}
		if info&0x20 != 0 {
			r.string()
		}
	}
	read.isType = kind == 7

	return read, r.content(kind), true
}

// content reads a block's content and returns its length.
func (r *reader) content(kind byte) uint64 {
	switch kind {
	case 1: // Deleted
		return r.uint()
	case 2: // JSON
		count := r.uint()
		for i := uint64(0); i < count && r.err == nil; i++ {
			r.string()
		}
		return count
	case 3: // Binary
		reads(r, r.ReadVarBytes)
	case 4: // String
		length := uint64(0)
		for _, char := range r.string() {
			length += uint64(utf16.RuneLen(char))
		}
		return length
	case 5: // Embed
		r.string()
	case 6: // Format
		r.string()
		r.string()
	case 7: // Type, of which an element and a hook have a name
		if of := r.byte(); of == 3 || of == 5 {
			r.string()
		}
	case 8: // Any
		count := r.uint()
		for i := uint64(0); i < count && r.err == nil; i++ {
			reads(r, r.ReadAny)
		}
		return count
	case 9: // Document
		r.string()
		reads(r, r.ReadAny)
	default:
		r.err = errors.Join(r.err, errUnread)
	}

	return 1
}
