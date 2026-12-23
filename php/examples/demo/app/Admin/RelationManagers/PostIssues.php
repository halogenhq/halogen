<?php

declare(strict_types=1);

namespace App\Admin\RelationManagers;

use App\Models\Post;
use Halogen\Eloquent\Columns;
use Halogen\Eloquent\Relation;

/** @extends LedIssues<Post> */
final class PostIssues extends LedIssues
{
    public function relationship(Columns $post): Relation
    {
        return $post->issues;
    }
}
