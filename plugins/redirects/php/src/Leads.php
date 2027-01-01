<?php

declare(strict_types=1);

namespace Halogen\Redirects;

use Illuminate\Validation\ValidationException;

/**
 * Follows the redirects, and refuses one that the website couldn't answer with.
 *
 * @internal
 */
final readonly class Leads
{
    /** How many redirects in a row are followed before they count as a circle. */
    private const int LONGEST_CHAIN = 10;

    public function __construct(private Website $website) {}

    /** Where the path leads, by its nearest redirect, once the redirects that follow it lead somewhere. */
    public function of(string $path): Lead
    {
        return $this->follow($path, null);
    }

    /**
     * @param  int|null  $id  Null for a redirect to add.
     *
     * @throws ValidationException
     */
    public function check(?int $id, string $from, string $to): void
    {
        $origins = $this->website->externalOrigins;
        $problems = [];
        if (! Address::hasValidWildcard($from)) {
            $problems['from_path'] = __('A * stands at the end alone, after a slash, as in /blog/*.');
        }
        if (! Address::isAllowed($to, $origins)) {
            $problems['to_path'] = $origins === []
                ? __('Enter a path of the website, such as /about.')
                : __('Enter a path of the website, such as /about, or an address of :websites.', ['websites' => implode(', ', $origins)]);
        } elseif (str_contains($to, '*') && (Address::section($from) === null || ! Address::hasValidWildcard($to))) {
            $problems['to_path'] = __('A * stands at the end alone, and only where the old address ends in one too.');
        }
        if ($problems === [] && $this->follow($from, (new Redirect)->forceFill(['id' => $id, 'from_path' => $from, 'to_path' => $to]))->isBroken) {
            $problems['to_path'] = __('This address leads back to the old one.');
        }
        if ($problems !== []) {
            throw ValidationException::withMessages($problems);
        }
    }

    private function follow(string $path, ?Redirect $proposed): Lead
    {
        $first = new Lead;
        $passed = [];
        for ($hop = 0; $hop < self::LONGEST_CHAIN; $hop++) {
            $redirect = self::nearest($path, $proposed);
            if ($redirect === null) {
                return $first;
            }
            $address = Address::filled($redirect->from_path, $redirect->to_path, $path);
            if (! Address::isAllowed($address, $this->website->externalOrigins)) {
                return $first->address === null ? new Lead(isBroken: true) : $first;
            }
            $next = Address::pathOf($address);
            // A section may lead to a page inside itself, whose own redirect changes nothing.
            if ($first->address !== null && $next === $path) {
                return $first;
            }
            if ($first->address === null) {
                $first = new Lead($redirect, $address);
            }
            if (! str_starts_with($address, '/')) {
                return $first;
            }
            $passed[$path] = true;
            $path = $next;
            if (isset($passed[$path])) {
                break;
            }
        }

        return new Lead(isBroken: true);
    }

    /** With the proposed redirect in place of the row that it changes. */
    private static function nearest(string $path, ?Redirect $proposed): ?Redirect
    {
        $addresses = Address::candidates($path);
        $redirects = Redirect::query()->whereIn('from_path', $addresses)->get();
        if ($proposed !== null) {
            $redirects = $redirects->reject(fn (Redirect $redirect): bool => $redirect->id === $proposed->id || $redirect->from_path === $proposed->from_path)->push($proposed);
        }
        $byAddress = $redirects->keyBy('from_path');
        foreach ($addresses as $address) {
            if ($byAddress->has($address)) {
                return $byAddress->get($address);
            }
        }

        return null;
    }
}
