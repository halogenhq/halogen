<?php

declare(strict_types=1);

namespace Halogen\Redirects;

use Illuminate\Database\Eloquent\Collection;
use Illuminate\Support\Facades\Gate;
use Illuminate\Support\Str;
use RuntimeException;
use Symfony\Component\HttpFoundation\StreamedResponse;

/** The redirects to a post that the website no longer has, such as an editor's that outlived it. Their readers get a 404. */
final class BrokenLinks
{
    /** @return Collection<int, Redirect> The oldest first. */
    public static function get(): Collection
    {
        $path = config()->string('redirects.post_path');
        /** @var class-string<HasLink> $posts */
        $posts = config()->string('redirects.post_model');
        $redirects = Redirect::query()->whereLike('to_path', "{$path}%", caseSensitive: true)->orderBy('id')->get();
        $served = array_flip($posts::linkEndings());

        // LIKE's _ matches any character.
        return $redirects->filter(fn (Redirect $redirect): bool => str_starts_with($redirect->to_path, $path) && ! isset($served[Str::after($redirect->to_path, $path)]))->values();
    }

    public function __invoke(): StreamedResponse
    {
        Gate::authorize('create', Redirect::class);
        $links = self::get();

        return response()->streamDownload(function () use ($links): void {
            $csv = fopen('php://output', 'w') ?: throw new RuntimeException('The output opens for no write.');
            fputcsv($csv, ['from_path', 'to_path'], escape: '');
            foreach ($links as $link) {
                fputcsv($csv, [$link->from_path, $link->to_path], escape: '');
            }
        }, 'broken-links.csv', ['Content-Type' => 'text/csv; charset=utf-8']);
    }
}
