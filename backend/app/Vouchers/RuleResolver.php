<?php

namespace App\Vouchers;

use App\Vouchers\Exceptions\InvalidRuleClass;
use App\Vouchers\Rules\AbstractRule;
use Illuminate\Contracts\Container\Container;
use ReflectionClass;

/**
 * Turns a `rules.class` value into a rule instance.
 *
 * Instances come from the container, so a rule declares its dependencies
 * (a weather client, a clock…) in its constructor, and tests can swap them.
 */
final readonly class RuleResolver
{
    public function __construct(
        private Container $container,
    ) {}

    /**
     * @throws InvalidRuleClass
     */
    public function resolve(string $class): AbstractRule
    {
        // Only concrete rules may be built from a database value, never an arbitrary class.
        if (! is_subclass_of($class, AbstractRule::class) || (new ReflectionClass($class))->isAbstract()) {
            throw InvalidRuleClass::for($class);
        }

        $rule = $this->container->make($class);

        // A container binding could still hand back something else.
        if (! $rule instanceof AbstractRule) {
            throw InvalidRuleClass::for($class);
        }

        return $rule;
    }
}
