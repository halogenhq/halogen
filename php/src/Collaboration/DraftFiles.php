<?php

declare(strict_types=1);

namespace Halogen\Collaboration;

use Halogen\Collaboration\Yjs\Images;
use Halogen\Collaboration\Yjs\Update;
use Illuminate\Container\Attributes\Scoped;
use Throwable;

/**
 * Gives a draft the files that a save of the record stored, in the place of their uploads. The document would hold the
 * token of an upload that is gone, and refuse the next save.
 *
 * @internal
 */
#[Scoped]
final readonly class DraftFiles
{
    public function __construct(private Drafts $drafts, private DraftRelay $relay) {}

    /**
     * Call it once the save commits.
     *
     * @param  array<string, array{string, ?string}>  $files  The path of each file and its public URL, by its token.
     * @return bool Whether the uploads are free to go. A draft that still names them keeps them.
     */
    public function settle(Document $document, array $files): bool
    {
        try {
            $update = $this->drafts->change($document, fn (Update $state): ?Update => Images::settle($state, $files));
            if ($update !== null) {
                $this->relay->send($document, $update, toOthers: false);
            }

            return true;
        } catch (Throwable $failure) {
            report($failure);

            return false;
        }
    }
}
