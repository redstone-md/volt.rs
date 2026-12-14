// Error and access boundaries of the App Router tree. They reset when `resetKey` changes.
import { Component, createElement as h } from "react";
import { accessStatus, isNotFound, readRedirect } from "./errors.js";

/**
 * Catches errors until `resetKey` changes. Boundaries are reset this way rather than remounted with a `key`,
 * which would also remount the layouts nested inside them on every navigation.
 */
class Boundary extends Component {
  constructor(props) {
    super(props);
    this.state = { error: null, key: props.resetKey };
  }
  static getDerivedStateFromError(error) {
    return { error };
  }
  static getDerivedStateFromProps(props, state) {
    return props.resetKey === state.key ? null : { error: null, key: props.resetKey };
  }
}

export class ErrorBoundary extends Boundary {
  render() {
    const { error } = this.state;
    if (!error) return this.props.children;
    if (accessStatus(error) !== null || readRedirect(error)) throw error;
    return h(this.props.fallback, { error, reset: () => this.setState({ error: null }) });
  }
}

/** Renders a segment's `not-found`, `forbidden` or `unauthorized` file for the matching status. */
export class AccessBoundary extends Boundary {
  render() {
    const { error } = this.state;
    // `forced`: the server already resolved the error to this boundary.
    if (this.props.forced) return this.fallback();
    if (!error) return this.props.children;
    if (accessStatus(error) !== this.props.status) throw error;
    return this.fallback();
  }
  /** `node`: the fallback already rendered by Server Components; else `fallback`, a component. */
  fallback() {
    return this.props.node ?? h(this.props.fallback);
  }
}

export class RootBoundary extends Component {
  constructor(props) {
    super(props);
    this.state = { error: null };
  }
  static getDerivedStateFromError(error) {
    return { error };
  }
  componentDidCatch(error) {
    const redirect = readRedirect(error);
    if (redirect) this.props.onRedirect(redirect);
    else if (isNotFound(error)) this.props.onNotFound();
    // Under `volt dev` the error shows in the overlay and the boundary stays mounted, so Fast Refresh can
    // render the fixed tree again; rethrown, it would unmount the root.
    else if (process.env.NODE_ENV === "production" || !window.__VOLT_REFRESH__) throw error;
  }
  componentDidUpdate(previous) {
    if (previous.view !== this.props.view && this.state.error) this.setState({ error: null });
  }
  render() {
    return this.state.error ? null : this.props.children;
  }
}

/** `global-error.tsx` around the root layout: it replaces the whole document until the next navigation. */
export class GlobalErrorBoundary extends Boundary {
  render() {
    const { error } = this.state;
    if (!error) return this.props.children;
    if (accessStatus(error) !== null || readRedirect(error)) throw error;
    return h(this.props.fallback, { error, reset: () => this.setState({ error: null }) });
  }
}
