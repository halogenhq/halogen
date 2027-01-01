<?php

declare(strict_types=1);

namespace Halogen\Webhooks;

use GuzzleHttp\Psr7\Utils;
use GuzzleHttp\TransferStats;
use Halogen\Network\PublicNetwork;
use Illuminate\Http\Client\PendingRequest;
use Illuminate\Queue\Jobs\SyncJob;
use Psr\Http\Message\ResponseInterface;
use Spatie\WebhookServer\CallWebhookJob;
use Spatie\WebhookServer\Signer\Signer;
use Throwable;

/** Calls a webhook's address once, and queues the next try. */
final class CallWebhook extends CallWebhookJob
{
    /** How many bytes of an answer are kept. */
    private const int ANSWER = 16 * 1024;

    /** @var list<int> The seconds before it tries again what failed before the call, such as a read of the database. */
    public array $backoff = [10, 60, 600];

    /** @var list<string> */
    private array $privateHosts = [];

    /** Calls the address, unless the webhook is gone with its deliveries or was turned off. */
    public function handle(): void
    {
        $delivery = Delivery::query()->with('endpoint')->find($this->uuid);
        if ($delivery?->endpoint === null) {
            $this->delete();

            return;
        }
        $webhook = $delivery->endpoint;
        if (! $webhook->is_active && ! ($this->meta['is_asked'] ?? false)) {
            $delivery->endUnsent();
            $this->delete();

            return;
        }
        if ($this->job instanceof SyncJob) {
            // It queues no other try, so this one is the last.
            $this->tries = 1;
        }
        $this->address($webhook);
        $this->privateHosts = app(Installed::class)->of($webhook->tenant)->privateHosts;
        parent::handle();
    }

    /** Ends a delivery that still waits for a call. */
    public function failed(Throwable $exception): void
    {
        Delivery::query()->find($this->uuid)?->endUnsent();
    }

    // The address and the secret may have changed since the call was queued.
    private function address(Endpoint $webhook): void
    {
        /** @var Signer $signer */
        $signer = app(config('webhook-server.signer'));
        $this->webhookUrl = $webhook->url;
        $this->headers[$signer->signatureHeaderName()] = $signer->calculateSignature($webhook->url, $this->getBody(), $webhook->secret);
    }

    protected function createRequest(): PendingRequest
    {
        return parent::createRequest()->withResponseMiddleware(
            fn (ResponseInterface $answer): ResponseInterface => $answer->withBody(Utils::streamFor(Utils::copyToString($answer->getBody(), self::ANSWER))),
        );
    }

    /** @return array<string, mixed> */
    protected function requestOptions(): array
    {
        $network = app(PublicNetwork::class);
        $network->check($this->getWebhookUrl(), $this->privateHosts);

        return [
            ...parent::requestOptions(),
            ...$network->options($this->getWebhookUrl(), $this->privateHosts),
            // Without the answer, which Spatie's events would carry whole to a queued listener.
            'on_stats' => function (TransferStats $stats): void {
                $this->transferStats = new TransferStats($stats->getRequest(), null, $stats->getTransferTime(), $stats->getHandlerErrorData(), $stats->getHandlerStats());
            },
        ];
    }
}
