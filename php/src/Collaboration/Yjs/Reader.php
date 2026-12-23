<?php

declare(strict_types=1);

namespace Halogen\Collaboration\Yjs;

/**
 * Reads bytes as lib0, the encoding under Yjs, writes them. It refuses what a browser couldn't read back.
 *
 * @internal
 */
final class Reader
{
    // JavaScript's safe integers.
    private const int MAX_INTEGER = (1 << 53) - 1;

    private const int MAX_DEPTH = 100;

    private int $at = 0;

    public function __construct(private readonly string $bytes) {}

    /** @phpstan-impure */
    public function byte(): int
    {
        return ord($this->take(1));
    }

    public function integer(): int
    {
        for ($value = $shift = 0; ; $shift += 7) {
            $byte = $this->byte();
            $value |= ($byte & 0x7F) << $shift;
            if ($shift > 49 || $value > self::MAX_INTEGER) {
                throw new InvalidUpdate;
            }
            if ($byte < 0x80) {
                return $value;
            }
        }
    }

    public function bytes(): string
    {
        return $this->take($this->integer());
    }

    public function text(): string
    {
        $text = $this->bytes();

        return mb_check_encoding($text, 'UTF-8') ? $text : throw new InvalidUpdate;
    }

    public function json(): string
    {
        $json = $this->text();

        return json_validate($json, self::MAX_DEPTH + 1) ? $json : throw new InvalidUpdate;
    }

    public function id(): BlockId
    {
        return new BlockId($this->integer(), $this->integer());
    }

    /**
     * What the callback reads, as it was written.
     *
     * @param  callable(): mixed  $read
     */
    public function raw(callable $read): string
    {
        $from = $this->at;
        $read();

        return substr($this->bytes, $from, $this->at - $from);
    }

    /** A value of any type, which it passes over. */
    public function value(int $depth = 0): void
    {
        if ($depth > self::MAX_DEPTH) {
            throw new InvalidUpdate;
        }
        switch ($this->byte()) {
            case 127: case 126: case 121: case 120:
                break;
            case 125:
                for ($length = 1; $this->byte() >= 0x80; $length++) {
                    if ($length > 8) {
                        throw new InvalidUpdate;
                    }
                }
                break;
            case 124:
                $this->take(4);
                break;
            case 123: case 122:
                $this->take(8);
                break;
            case 119:
                $this->text();
                break;
            case 118:
                for ($left = $this->integer(); $left > 0; $left--) {
                    $this->text();
                    $this->value($depth + 1);
                }
                break;
            case 117:
                for ($left = $this->integer(); $left > 0; $left--) {
                    $this->value($depth + 1);
                }
                break;
            case 116:
                $this->bytes();
                break;
            default:
                throw new InvalidUpdate;
        }
    }

    public function end(): void
    {
        if ($this->at !== strlen($this->bytes)) {
            throw new InvalidUpdate;
        }
    }

    private function take(int $length): string
    {
        if ($length > strlen($this->bytes) - $this->at) {
            throw new InvalidUpdate;
        }
        $taken = substr($this->bytes, $this->at, $length);
        $this->at += $length;

        return $taken;
    }
}
