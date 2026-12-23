<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Wire;

use Halogen\Tests\Fixtures\Newsroom\Article;
use Halogen\Tests\Fixtures\Newsroom\Editor;
use Halogen\Tests\Fixtures\Newsroom\Issue;
use Halogen\Tests\Fixtures\Newsroom\Publication;
use Halogen\Tests\WireTestCase;

/** Ada's two publications, each with an issue and its article. */
final readonly class Desk
{
    public Publication $forge;

    public Publication $anvil;

    public Editor $ada;

    public Issue $issue;

    public Issue $other;

    public Article $article;

    public Article $foreign;

    public function __construct()
    {
        [$this->forge, $this->anvil] = array_map(fn (string $slug): Publication => Publication::query()->forceCreate(['name' => ucfirst($slug), 'slug' => $slug]), ['forge', 'anvil']);
        $this->ada = WireTestCase::editor('editor', $this->forge, $this->anvil);
        $this->issue = Issue::query()->create(['publication_id' => $this->forge->id, 'title' => 'June', 'note' => 'late']);
        $this->other = Issue::query()->create(['publication_id' => $this->anvil->id, 'title' => 'July']);
        $this->article = Article::query()->create(['issue_id' => $this->issue->id, 'author_id' => $this->ada->id, 'title' => 'Borrowing']);
        $this->foreign = Article::query()->create(['issue_id' => $this->other->id, 'author_id' => $this->ada->id, 'title' => 'Lending']);
    }
}
