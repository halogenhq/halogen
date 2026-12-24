<?php

declare(strict_types=1);

namespace Halogen\Assistant\Model;

use Closure;
use Generator;
use GuzzleHttp\RequestOptions;
use Illuminate\Contracts\Events\Dispatcher;
use Illuminate\Http\Client\ConnectionException;
use Illuminate\Http\Client\PendingRequest;
use Illuminate\Http\Client\RequestException;
use Illuminate\Http\Client\Response;
use Illuminate\Support\Carbon;
use Illuminate\Support\Sleep;
use Laravel\Ai\Providers\Provider;
use Psr\Http\Message\StreamInterface;
use Throwable;

/**
 * Sends a step as the SDK's gateway does and reads its answer for the run. The SDK's own reader skips an event that isn't
 * JSON, takes one of any size, waits without a sign of life, and turns arguments that aren't an object into none.
 *
 * @internal
 */
trait ReadsAnswers
{
    private const int ATTEMPTS = 3;

    // How long a provider may take to begin its answer.
    private const int HEADER_SECONDS = 120;

    public ?ModelAnswer $answer = null;

    public function __construct(Dispatcher $events, private readonly StepListener $listener)
    {
        parent::__construct($events);
    }

    /** @param Generator<int, array<string, mixed>> $events */
    abstract private function read(Generator $events): ModelAnswer;

    protected function client(Provider $provider, ?int $timeout = null): PendingRequest
    {
        // Guzzle 7 has no stream factory, and its `read_timeout` starts once the headers are in.
        return parent::client($provider, self::HEADER_SECONDS)->withOptions(
            defined(RequestOptions::class.'::STREAM_FACTORY') ? ['stream_factory' => new TickingStreams] : ['read_timeout' => 1],
        );
    }

    /**
     * @param  StreamInterface  $streamBody
     * @param  array<mixed>  $pausedContent
     * @return Generator<int, never, mixed, null>
     */
    protected function processTextStream(string $invocationId, Provider $provider, string $model, $streamBody, array $pausedContent = []): Generator
    {
        try {
            $this->answer = $this->read((new EventStream($streamBody, $this->listener))->events());
        } finally {
            $streamBody->close();
        }
        yield from [];

        return null;
    }

    protected function withErrorHandling(string $providerName, Closure $callback): mixed
    {
        for ($attempt = 1; ; $attempt++) {
            $this->listener->beat(self::HEADER_SECONDS);
            try {
                return $callback();
            } catch (RequestException|ConnectionException $exception) {
                $response = $exception instanceof RequestException ? $exception->response : null;
            } catch (Throwable) {
                throw ProviderFailed::lost();
            }
            $status = $response?->status();
            if ($attempt === self::ATTEMPTS || ($status !== null && $status !== 429 && $status < 500)) {
                throw $status === null ? ProviderFailed::lost() : ProviderFailed::answered($status);
            }
            $this->wait(self::retryAfter($response) ?? 0.5 * 2 ** ($attempt - 1));
        }
    }

    private function wait(float $seconds): void
    {
        $this->listener->waits($seconds);
        for ($left = $seconds; $left > 0; $left--) {
            Sleep::for(min($left, 1))->seconds();
            $this->listener->beat();
        }
    }

    private static function retryAfter(?Response $response): ?float
    {
        $value = trim((string) $response?->header('Retry-After'));
        if ($value === '') {
            return null;
        }

        return ctype_digit($value) ? (float) $value : rescue(fn (): float => max(0.0, Carbon::now()->diffInSeconds(Carbon::parse($value))), report: false);
    }

    private static function count(mixed $usage, string $name): int
    {
        $count = data_get($usage, $name);

        return is_int($count) && $count > 0 ? $count : 0;
    }

    private static function string(mixed $value, string $name): string
    {
        $text = data_get($value, $name);

        return is_string($text) ? $text : '';
    }
}
