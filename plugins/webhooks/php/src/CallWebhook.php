<?php

declare(strict_types=1);

namespace Halogen\Webhooks;

use GuzzleHttp\Psr7\Utils;
use GuzzleHttp\TransferStats;
use Halogen\Network\PublicNetwork;
use Illuminate\Http\Client\PendingRequest;
use Psr\Http\Message\ResponseInterface;
use Spatie\WebhookServer\CallWebhookJob;

/** Calls a webhook's address once, and queues the next try. */
final class CallWebhook extends CallWebhookJob
{
    /** How many bytes of an answer are kept. */
    private const int ANSWER = 16 * 1024;

    /** @var list<string> */
    private array $privateHosts = [];

    /** Calls the address, unless the webhook is gone with its deliveries. */
    public function handle(): void
    {
        $webhook = Delivery::query()->with('endpoint')->find($this->uuid)?->endpoint;
        if ($webhook === null) {
            $this->delete();

            return;
        }
        $this->privateHosts = app(Installed::class)->of($webhook->tenant)->privateHosts;
        parent::handle();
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
