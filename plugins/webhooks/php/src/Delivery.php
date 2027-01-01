<?php

declare(strict_types=1);

namespace Halogen\Webhooks;

use Carbon\CarbonImmutable;
use Carbon\CarbonInterface;
use Closure;
use Illuminate\Database\Eloquent\Concerns\HasUuids;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\BelongsTo;
use Illuminate\Database\Eloquent\Relations\HasMany;
use JsonSerializable;
use Spatie\WebhookServer\BackoffStrategy\ExponentialBackoffStrategy;
use Spatie\WebhookServer\WebhookCall;
use stdClass;
use Throwable;

/**
 * An event that was sent to a webhook.
 *
 * @property string $id What the `Webhook-Id` header holds.
 * @property int $endpoint_id
 * @property string $event
 * @property mixed $payload
 * @property DeliveryStatus $status
 * @property int $attempts
 * @property int|null $response_status
 * @property CarbonImmutable $created_at
 * @property CarbonImmutable|null $finished_at
 * @property-read Endpoint|null $endpoint
 */
final class Delivery extends Model
{
    use HasUuids;

    public const null UPDATED_AT = null;

    protected $table = 'halogen_webhook_deliveries';

    protected $guarded = [];

    /** @param array<array-key, mixed>|JsonSerializable|stdClass $data */
    public static function bodyOf(string $event, array|JsonSerializable|stdClass $data): string
    {
        return json_encode(
            ['type' => $event, 'timestamp' => now()->utc()->format('Y-m-d\TH:i:s\Z'), 'data' => $data],
            JSON_THROW_ON_ERROR | JSON_PRESERVE_ZERO_FRACTION | JSON_UNESCAPED_SLASHES | JSON_UNESCAPED_UNICODE,
        );
    }

    /** @return BelongsTo<Endpoint, $this> */
    public function endpoint(): BelongsTo
    {
        return $this->belongsTo(Endpoint::class);
    }

    /** @return HasMany<DeliveryAttempt, $this> */
    public function tries(): HasMany
    {
        return $this->hasMany(DeliveryAttempt::class)->orderBy('number');
    }

    /**
     * Has the delivery wait for a call that a user asks for, which the returned function queues.
     *
     * @return Closure(): void
     */
    public function sendAgain(int $tries): Closure
    {
        $before = clone $this;
        $this->update(['status' => DeliveryStatus::Pending, 'finished_at' => null]);

        return fn () => $this->queue($tries, isAsked: true, before: $before);
    }

    /**
     * Queues the call, outside a transaction, whose writes the job reads. Where the queue refuses it, the delivery gets its
     * outcome from before, or ends as failed without one.
     *
     * @param  bool  $isAsked  Whether a user asked for it, who may send to a webhook that is off.
     */
    public function queue(int $tries, bool $isAsked = false, ?self $before = null): void
    {
        try {
            $this->call($tries, $isAsked);
        } catch (Throwable $error) {
            rescue(fn () => $this->settle($before->status ?? DeliveryStatus::Failed, $before === null ? now() : $before->finished_at));

            throw $error;
        }
    }

    /** Ends the delivery as failed if it still waits for a call. */
    public function endUnsent(): void
    {
        $this->settle(DeliveryStatus::Failed, now());
    }

    private function settle(DeliveryStatus $status, ?CarbonInterface $finishedAt): void
    {
        self::query()->whereKey($this->id)->where('status', DeliveryStatus::Pending)->update(['status' => $status, 'finished_at' => $finishedAt]);
    }

    private function call(int $tries, bool $isAsked): void
    {
        $webhook = $this->endpoint()->sole();
        $body = $this->getAttributes()['payload'];
        (new WebhookCall)
            ->useJob(CallWebhook::class)
            ->url($webhook->url)
            ->uuid($this->id)
            ->sendRawBody(is_string($body) ? $body : '')
            ->useSecret($webhook->secret)
            ->signUsing(config('webhook-server.signer'))
            ->withHeaders(config('webhook-server.headers'))
            ->withWebhookIdHeader(config('webhook-server.webhook_id_header_name'))
            ->meta(['halogen.webhooks' => $this->event, 'is_asked' => $isAsked])
            ->withTags(config('webhook-server.tags'))
            ->onConnection(config('webhook-server.connection'))
            ->onQueue(config('webhook-server.queue'))
            ->useHttpVerb('post')
            ->timeoutInSeconds(config('webhook-server.timeout_in_seconds'))
            ->verifySsl(config('webhook-server.verify_ssl'))
            ->maximumTries($tries)
            ->useBackoffStrategy(ExponentialBackoffStrategy::class)
            ->throwExceptionOnFailure(false)
            ->dispatch();
    }

    /** @return array<string, string> */
    protected function casts(): array
    {
        return [
            'payload' => 'object',
            'status' => DeliveryStatus::class,
            'attempts' => 'integer',
            'response_status' => 'integer',
            'created_at' => 'immutable_datetime',
            'finished_at' => 'immutable_datetime',
        ];
    }
}
