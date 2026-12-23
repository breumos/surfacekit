customElements.define("copy-button", class extends HTMLElement {
  connectedCallback() {
    this.querySelector("button").onclick = async ({ target }) => {
      await navigator.clipboard.writeText(this.querySelector("code").textContent);
      target.textContent = "Copied";
      setTimeout(() => (target.textContent = "Copy"), 1500);
    };
  }
});
