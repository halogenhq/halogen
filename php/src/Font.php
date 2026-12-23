<?php

declare(strict_types=1);

namespace Halogen;

use Halogen\Appearance\PageUrl;
use InvalidArgumentException;

/** A font of the panel's, with the stylesheet that loads it: `Font::make('Lexend')->url('/fonts/lexend.css')`. */
final class Font
{
    /** @internal */
    public private(set) ?string $url = null;

    private function __construct(public readonly string $family) {}

    /** @param string $family One name, such as `Lexend`. */
    public static function make(string $family): self
    {
        return preg_match('/^[\pL\pN][\pL\pN _-]*$/Du', $family) === 1
            ? new self($family)
            : throw new InvalidArgumentException("[{$family}] is no font's name: give one, such as `Lexend`.");
    }

    /** The stylesheet that loads it, which the application serves, since the panel's policy refuses another site's. */
    public function url(string $url): self
    {
        $this->url = PageUrl::check($url);

        return $this;
    }
}
