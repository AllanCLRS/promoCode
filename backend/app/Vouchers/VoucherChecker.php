<?php

namespace App\Vouchers;

use App\Models\Rule;
use App\Models\Voucher;
use App\Vouchers\Exceptions\RuleMisconfiguration;
use App\Vouchers\Exceptions\VoucherNotFound;
use Illuminate\Support\Facades\Log;

/**
 * Checks whether a voucher can be used right now.
 */
final readonly class VoucherChecker
{
    private const string UNAVAILABLE_MESSAGE = 'Cette condition ne peut pas être vérifiée pour le moment.';

    public function __construct(
        private RuleResolver $resolver,
    ) {}

    /**
     * @throws VoucherNotFound
     */
    public function check(string $code): VoucherCheckResult
    {
        $voucher = Voucher::query()
            ->where('normalized_code', CodeNormalizer::normalize($code))
            ->where('is_active', true)
            ->with('rules')
            ->first() ?? throw VoucherNotFound::forCode($code);

        $context = new RuleContext(now: now()->toImmutable());

        // Every rule is evaluated, even after a failure, so the customer sees every unmet condition.
        $checks = [];
        foreach ($voucher->rules as $rule) {
            $checks[] = $this->checkRule($voucher, $rule, $context);
        }

        return new VoucherCheckResult($voucher->code, $checks, $context->now);
    }

    private function checkRule(Voucher $voucher, Rule $rule, RuleContext $context): RuleCheck
    {
        $handler = null;

        try {
            $handler = $this->resolver->resolve($rule->class);

            return new RuleCheck(
                $handler->key(),
                $handler->label(),
                $handler->check($context, $rule->data, $rule->pivot->configuration),
            );
        } catch (RuleMisconfiguration $e) {
            // A data error: fail closed on this rule, keep checking the others, and tell the team.
            Log::error('Misconfigured voucher rule.', [
                'voucher' => $voucher->code,
                'rule' => $rule->class,
                'voucher_rule_id' => $rule->pivot->id,
                'error' => $e->getMessage(),
            ]);

            return new RuleCheck(
                $handler?->key() ?? 'unavailable',
                $handler?->label() ?? 'Condition',
                RuleResult::failed(self::UNAVAILABLE_MESSAGE),
            );
        }
    }
}
