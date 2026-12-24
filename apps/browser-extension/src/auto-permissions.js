'use strict';
// The options document holds this origin-wide Web Lock from review until the
// user's separate Allow/Cancel gesture finishes. The browser releases it if
// the page disappears; the persisted journal can then be reconciled by a
// restarted worker. Only the ordinary options page can send these commands.
globalThis.LiquidAutoPermissions = (() => {
  const lock = 'liquid-automatic-rule-review';
  const pendingKey = 'liquidAutomaticPermissionReview';
  const ownedKey = 'liquidAutomaticOwnedPermissions';
  const groups = ['permissions', 'origins'];
  const empty = () => ({permissions: [], origins: []});
  const any = grant => groups.some(group => grant[group].length > 0);
  function union(first, second) {
    return Object.fromEntries(groups.map(group => [group, [...new Set([...first[group], ...second[group]])]]));
  }
  async function missing(permissions, grant) {
    const result = empty();
    for (const group of groups) {
      for (const value of grant[group]) {
        if (!await permissions.contains({[group]: [value]})) result[group].push(value);
      }
    }
    return result;
  }

  class Rules {
    constructor({storage, permissions, transfers, configKey, instanceKey, attach, recover}) {
      Object.assign(this, {storage, permissions, transfers, configKey, instanceKey, attach, recover});
      this.tail = Promise.resolve();
    }
    // Browser events and settings messages can both mutate the journal. Take
    // a fresh storage snapshot only after preceding operations have settled.
    run(action) {
      const result = this.tail.then(action);
      this.tail = result.catch(() => {});
      return result;
    }
    async state() {
      return this.storage.get([this.configKey, this.instanceKey, pendingKey, ownedKey, LiquidAutoCapture.key]);
    }
    check(state, target) {
      if (state[this.configKey] && state[this.configKey].origin !== target.origin) throw new Error('disable_first');
      if (state[LiquidAutoCapture.key] || this.transfers.busy) throw new Error('busy');
    }
    async prepare(id, target) {
      await this.reconcile(); // A closed page may have left a previous journal.
      const state = await this.state();
      this.check(state, target);
      const request = await missing(this.permissions, LiquidAutoPolicy.permission(target));
      await this.storage.set({[pendingKey]: {id, target, request}});
      return {request};
    }
    async complete(id) {
      const state = await this.state();
      const pending = state[pendingKey];
      if (!pending || pending.id !== id) throw new Error('review_again');
      const target = pending.target;
      try {
        this.check(state, target);
        if (!await this.permissions.contains(LiquidAutoPolicy.permission(target))) throw new Error('permission');
        this.check(await this.state(), target);
        // One write makes both the accepted rule and the scopes acquired on
        // its behalf durable. The baseline excludes already-held permissions.
        await this.storage.set({
          [this.configKey]: target,
          [this.instanceKey]: state[this.instanceKey] ?? crypto.randomUUID(),
          [ownedKey]: union(state[ownedKey] ?? empty(), pending.request),
        });
      } catch (error) {
        await this.reconcile();
        throw error;
      }
      await this.storage.remove(pendingKey);
      await this.attach();
    }
    async cancel(id, requested) {
      if ((await this.state())[pendingKey]?.id !== id) return;
      if (requested) await this.reconcile();
      else await this.storage.remove(pendingKey);
    }
    async disable() {
      const state = await this.state();
      if (state[pendingKey]) throw new Error('busy');
      await this.storage.remove(this.configKey);
      await this.attach();
      if (state[LiquidAutoCapture.key]) await this.recover().catch(() => {});
      await this.reconcile();
    }
    async reconcile() {
      const state = await this.state();
      const pending = state[pendingKey];
      if (!pending && !state[ownedKey]) return;
      let held = state[ownedKey] ?? empty();
      if (pending) {
        const absent = await missing(this.permissions, pending.request);
        const granted = Object.fromEntries(groups.map(group => [
          group, pending.request[group].filter(value => !absent[group].includes(value))
        ]));
        held = union(held, granted);
        await this.storage.set({[ownedKey]: held});
        await this.storage.remove(pendingKey);
      }
      const ticket = state[LiquidAutoCapture.key];
      let keep = state[this.configKey] ? LiquidAutoPolicy.permission(state[this.configKey]) : empty();
      if (ticket) {
        // A detached rule can still own an original in the browser.
        try {
          const original = LiquidAutoPolicy.rule(new URL(ticket.url).origin);
          keep = union(keep, LiquidAutoPolicy.permission(original));
        } catch { return; } // Preserve recovery access for a damaged record.
      } else if (this.transfers.busy) {
        return !state[this.configKey] && any(held);
      }
      const unused = Object.fromEntries(groups.map(group => [
        group, held[group].filter(value => !keep[group].includes(value))
      ]));
      if (!any(unused)) return;
      await this.permissions.remove(unused);
      const absent = await missing(this.permissions, unused);
      const retained = Object.fromEntries(groups.map(group => [
        group, held[group].filter(value => !absent[group].includes(value))
      ]));
      await this.storage.set({[ownedKey]: retained});
    }
  }
  return {lock, pendingKey, ownedKey, Rules, any};
})();
