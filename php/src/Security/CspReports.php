<?php

declare(strict_types=1);

namespace Halogen\Security;

/**
 * Reads what a browser reports of the policy, in the list of the Reporting API, in the single report of its shape that
 * Safari sends, or in the object of `report-uri`.
 *
 * @internal
 */
final class CspReports
{
    /** @return list<array{page: string, directive: string, blocked: string, source: string, disposition: string}>|null Null for another body. */
    public static function read(string $body): ?array
    {
        $sent = json_decode($body, true);
        if (! is_array($sent)) {
            return null;
        }
        if (! array_is_list($sent) || $sent === [] && ! str_starts_with(ltrim($body), '[')) {
            return match (true) {
                array_key_exists('csp-report', $sent) => [self::violation($sent['csp-report'])],
                self::isViolation($sent) => [self::violation($sent['body'] ?? null)],
                default => null,
            };
        }
        $violations = [];
        foreach ($sent as $report) {
            // The same endpoint may hear of a deprecation, or of a crash.
            if (is_array($report) && self::isViolation($report)) {
                $violations[] = self::violation($report['body'] ?? null);
            }
        }

        return $violations;
    }

    /** @param array<mixed> $report */
    private static function isViolation(array $report): bool
    {
        return ($report['type'] ?? null) === 'csp-violation';
    }

    /**
     * Never a query, which may hold what a user searched for, nor the sample of the refused code.
     *
     * @return array{page: string, directive: string, blocked: string, source: string, disposition: string}
     */
    private static function violation(mixed $report): array
    {
        $report = is_array($report) ? $report : [];
        $text = fn (string $name, string $former): string => self::text($report[$name] ?? $report[$former] ?? null);
        $line = $text('lineNumber', 'line-number');

        return [
            'page' => self::withoutQuery($text('documentURL', 'document-uri')),
            'directive' => $text('effectiveDirective', 'effective-directive'),
            'blocked' => self::withoutQuery($text('blockedURL', 'blocked-uri')),
            'source' => self::withoutQuery($text('sourceFile', 'source-file')).($line === '' ? '' : ":{$line}"),
            'disposition' => $text('disposition', 'disposition'),
        ];
    }

    // A line break would write a line of its own into the log.
    private static function text(mixed $value): string
    {
        return is_scalar($value) ? (string) preg_replace('/[[:cntrl:]]+/', ' ', (string) $value) : '';
    }

    private static function withoutQuery(string $url): string
    {
        return substr($url, 0, strcspn($url, '?#'));
    }
}
