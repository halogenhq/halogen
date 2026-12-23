<?php

declare(strict_types=1);

namespace App\Enums;

use Halogen\HasLabel;

enum Role: string implements HasLabel
{
    use Labelled;

    case Admin = 'admin';
    case Editor = 'editor';
    case Author = 'author';
    case Contributor = 'contributor';
    case Moderator = 'moderator';
    case Viewer = 'viewer';

    /** The magazine's content: posts, the taxonomy, issues, settings and the events' programme. */
    public function canEdit(): bool
    {
        return $this === self::Admin || $this === self::Editor;
    }

    /** The community: comments, meetups, venues and subscribers. */
    public function canModerate(): bool
    {
        return $this->canEdit() || $this === self::Moderator;
    }

    /** Whoever writes posts of their own and reaches no one else's. */
    public function isWriter(): bool
    {
        return $this === self::Author || $this === self::Contributor;
    }
}
