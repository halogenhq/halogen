<?php

declare(strict_types=1);

namespace Halogen\Assistant\Model;

use Generator;
use Illuminate\Support\Sleep;
use JsonException;
use Psr\Http\Message\StreamInterface;
use Throwable;

/**
 * Reads the server-sent events of a provider's answer: each one JSON, of a bounded size, no more than a step may take, and none
 * after a long silence.
 *
 * @internal
 */
final class EventStream
{
    public const int IDLE_SECONDS = 300;

    public const int EVENT_BYTES = 1 << 20;

    public const int STEP_BYTES = 32 << 20;

    private string $buffer = '';

    private int $read = 0;

    private bool $started = false;

    private float $heard;

    public function __construct(private readonly StreamInterface $body, private readonly StepListener $listener)
    {
        $this->heard = microtime(true);
    }

    /** @return Generator<int, array<string, mixed>> */
    public function events(): Generator
    {
        $data = [];
        $bytes = 0;
        while (($line = $this->line(self::EVENT_BYTES - $bytes)) !== null) {
            if ($line !== '') {
                $bytes += strlen($line) + 1;
                if ($line === 'data' || str_starts_with($line, 'data:')) {
                    $data[] = preg_replace('/^ /', '', substr($line, 5)) ?? '';
                }

                continue;
            }
            $event = implode("\n", $data);
            [$data, $bytes] = [[], 0];
            if (trim($event) === '[DONE]') {
                return;
            }
            if ($event !== '') {
                yield self::decode($event);
            }
        }
    }

    /** @return array<string, mixed> */
    private static function decode(string $event): array
    {
        try {
            $read = json_decode($event, true, flags: JSON_THROW_ON_ERROR);
        } catch (JsonException) {
            throw ProviderFailed::unreadable();
        }

        /** @var array<string, mixed> */
        return is_array($read) ? $read : throw ProviderFailed::unreadable();
    }

    // A line without its break, or null once the stream ended. An event that no blank line ended doesn't count.
    private function line(int $left): ?string
    {
        while (preg_match('/\r\n|\n|\r(?!$)/D', $this->buffer, $break, PREG_OFFSET_CAPTURE) !== 1) {
            if (strlen($this->buffer) > $left) {
                throw ProviderFailed::unreadable();
            }
            if (! $this->fill()) {
                return null;
            }
        }
        [$mark, $at] = $break[0];
        if ($at > $left) {
            throw ProviderFailed::unreadable();
        }
        $line = substr($this->buffer, 0, $at);
        $this->buffer = substr($this->buffer, $at + strlen($mark));
        if (! $this->started) {
            $this->started = true;
            $line = preg_replace('/^\xEF\xBB\xBF/', '', $line) ?? $line;
        }

        return $line;
    }

    private function fill(): bool
    {
        while (! $this->body->eof()) {
            $asked = microtime(true);
            try {
                $read = $this->body->read(8192);
            } catch (Throwable) {
                if ($this->body->getMetadata('timed_out') !== true) {
                    throw ProviderFailed::lost();
                }
                $read = '';
            }
            if ($read !== '') {
                $this->buffer .= $read;
                $this->read += strlen($read);
                if ($this->read > self::STEP_BYTES) {
                    throw new ProviderFailed('The AI provider sent more than '.(self::STEP_BYTES >> 20).' MB in one step.');
                }
                $this->heard = microtime(true);
                $this->listener->beat();

                return true;
            }
            if (microtime(true) - $this->heard > self::IDLE_SECONDS) {
                throw new ProviderFailed('The AI provider sent nothing for '.intdiv(self::IDLE_SECONDS, 60).' minutes.');
            }
            $this->listener->beat();
            if (microtime(true) - $asked < 0.05) {
                Sleep::for(50)->milliseconds();
            }
        }

        return false;
    }
}
