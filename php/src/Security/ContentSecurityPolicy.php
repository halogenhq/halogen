<?php

declare(strict_types=1);

namespace Halogen\Security;

use InvalidArgumentException;

/**
 * What the pages of a panel may load. A script and a `<style>` element run with the request's nonce alone.
 *
 * @internal
 */
final readonly class ContentSecurityPolicy
{
    public const string REPORT_GROUP = 'halogen-csp';

    private const array UNSAFE_SCRIPTS = ["'unsafe-eval'", "'unsafe-inline'", "'unsafe-hashes'", '*'];

    /**
     * @param  array<value-of<Directive>, list<string>>  $sources  The host's, after the panel's own.
     * @param  string|true|null  $reports  The URL of a collector, or true for the panel's own route.
     * @param  list<string>  $disks  Those whose files the pages show.
     */
    public function __construct(private array $sources = [], private string|bool|null $reports = null, private bool $isReportOnly = false, public array $disks = []) {}

    /** @param array<string> $sources */
    public function allow(Directive $directive, array $sources): self
    {
        foreach ($sources as $source) {
            self::check($directive->value, $source);
            $isUnsafe = match ($directive) {
                Directive::ScriptSrc => in_array(strtolower($source), self::UNSAFE_SCRIPTS, true),
                Directive::StyleSrc => strtolower($source) === "'unsafe-inline'",
                default => false,
            };
            if ($isUnsafe) {
                throw new InvalidArgumentException("The panel runs the scripts and styles that carry its nonce alone, so `{$directive->value}` can't allow [{$source}].");
            }
        }

        return new self([...$this->sources, $directive->value => [...$this->sources[$directive->value] ?? [], ...array_values($sources)]], $this->reports, $this->isReportOnly, $this->disks);
    }

    public function allowDisk(string $disk): self
    {
        return new self($this->sources, $this->reports, $this->isReportOnly, [...$this->disks, $disk]);
    }

    public function withDiskOrigins(): self
    {
        $origins = DiskOrigins::of($this->disks);

        return $this->allow(Directive::ImgSrc, $origins)->allow(Directive::MediaSrc, $origins);
    }

    public function reportTo(string $url): self
    {
        self::check('report-uri', $url);

        return new self($this->sources, $url, $this->isReportOnly, $this->disks);
    }

    public function reportToPanel(): self
    {
        return new self($this->sources, true, $this->isReportOnly, $this->disks);
    }

    public function reportOnly(): self
    {
        return new self($this->sources, $this->reports, true, $this->disks);
    }

    public function reportsToPanel(): bool
    {
        return $this->reports === true;
    }

    /** @param string $own The URL of the panel's own route. */
    public function reportUrl(string $own): ?string
    {
        return $this->reports === true ? $own : ($this->reports ?: null);
    }

    public function headerName(): string
    {
        return $this->isReportOnly ? 'Content-Security-Policy-Report-Only' : 'Content-Security-Policy';
    }

    /**
     * @param  string|null  $assets  The origin that serves the bundle, where it isn't the application's.
     * @param  string|null  $socket  The origin of the broadcast server.
     */
    public function header(string $nonce, ?string $assets = null, ?string $socket = null, ?string $reportUrl = null): string
    {
        $styles = ["'self'", "'nonce-{$nonce}'", $assets, ...$this->of(Directive::StyleSrc)];
        // One that is left to `default-src` appears once the host adds to it.
        $added = fn (Directive $directive): array => $this->of($directive) === [] ? [] : ["'self'", ...$this->of($directive)];
        $directives = [
            'default-src' => ["'self'"],
            'script-src' => ["'nonce-{$nonce}'", "'strict-dynamic'", ...$this->of(Directive::ScriptSrc)],
            // A browser that knows the two after it reads those instead.
            'style-src' => $styles,
            'style-src-elem' => $styles,
            'style-src-attr' => ["'unsafe-inline'"],
            'img-src' => ["'self'", 'data:', 'blob:', $assets, ...$this->of(Directive::ImgSrc)],
            'font-src' => ["'self'", $assets, ...$this->of(Directive::FontSrc)],
            'connect-src' => ["'self'", $socket, ...$this->of(Directive::ConnectSrc)],
            'media-src' => $added(Directive::MediaSrc),
            'frame-src' => $added(Directive::FrameSrc),
            'worker-src' => $added(Directive::WorkerSrc),
            'object-src' => ["'none'"],
            'base-uri' => ["'none'"],
            'form-action' => ["'self'"],
            'frame-ancestors' => ["'self'", ...$this->of(Directive::FrameAncestors)],
            'report-uri' => [$reportUrl],
            'report-to' => $reportUrl === null ? [] : [self::REPORT_GROUP],
        ];
        $directives = array_filter(array_map(fn (array $sources): string => implode(' ', array_filter($sources)), $directives));

        return implode('; ', array_map(fn (string $name, string $sources): string => "{$name} {$sources}", array_keys($directives), $directives));
    }

    /** @return list<string> */
    private function of(Directive $directive): array
    {
        return $this->sources[$directive->value] ?? [];
    }

    private static function check(string $directive, string $source): void
    {
        if (preg_match('/^[^\s;,]+$/D', $source) !== 1) {
            throw new InvalidArgumentException("[{$source}] is no source of `{$directive}`: give one origin, scheme or keyword at a time.");
        }
    }
}
