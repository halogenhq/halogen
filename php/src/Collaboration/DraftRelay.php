<?php

declare(strict_types=1);

namespace Halogen\Collaboration;

use Halogen\Broadcasting\Channels;
use Halogen\Collaboration\Yjs\Update;
use Halogen\PanelDefinition;
use Halogen\Tenancy\CurrentTenant;
use Illuminate\Container\Attributes\Scoped;

/**
 * Hands an update to the other browsers that hold the document.
 *
 * @internal
 */
#[Scoped]
final readonly class DraftRelay
{
    public function __construct(private PanelDefinition $panel, private CurrentTenant $tenant) {}

    public function send(Document $document, Update $update, bool $toOthers): void
    {
        $channel = $this->panel->isBroadcasting ? Channels::of($this->panel, $this->tenant->get())?->document($document->resource, $document->key, $document->field) : null;
        if ($channel === null) {
            return;
        }
        $relayed = broadcast(DraftChanged::of($channel, $update));
        if ($toOthers) {
            $relayed->toOthers();
        }
    }
}
