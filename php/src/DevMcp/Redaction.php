<?php

declare(strict_types=1);

namespace Halogen\DevMcp;

use stdClass;

/**
 * Takes out of a schema what tells a secret or differs from run to run, and the drawings of its icons.
 *
 * @internal
 */
final readonly class Redaction
{
    private const string REDACTED = '[redacted]';

    private const string SECRET = '/(?:token|csrf|xsrf|password|secret|apikey)$/D';

    // A date alone holds from run to run.
    private const string TIMESTAMP = '/^\d{4}-\d{2}-\d{2}[T ]\d{2}:\d{2}(?::\d{2}(?:\.\d+)?)?(?:Z|[+-]\d{2}:?\d{2})?$/iD';

    public function __construct(private string $appUrl) {}

    public function of(mixed $value): mixed
    {
        return match (true) {
            $value instanceof stdClass => (object) $this->object((array) $value),
            is_array($value) => array_map($this->of(...), $value),
            is_string($value) => $this->text($value),
            default => $value,
        };
    }

    /**
     * @param  array<array-key, mixed>  $object
     * @return array<array-key, mixed>
     */
    private function object(array $object): array
    {
        unset($object['iconNodes']);
        foreach ($object as $key => $value) {
            // An object under `password` describes the field of that name.
            $isSecret = ! $value instanceof stdClass && preg_match(self::SECRET, strtolower(str_replace(['_', '-'], '', (string) $key))) === 1;
            $object[$key] = $isSecret ? self::REDACTED : $this->of($value);
        }

        return $object;
    }

    private function text(string $text): string
    {
        if (preg_match(self::TIMESTAMP, $text) === 1) {
            return '[timestamp]';
        }
        if ($this->appUrl !== '' && str_starts_with($text, $this->appUrl)) {
            $text = '{APP_URL}'.substr($text, strlen($this->appUrl));
        }

        return (string) preg_replace('/([?&]signature=)[^&]*/', '$1'.self::REDACTED, $text);
    }
}
