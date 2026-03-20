<xsl:stylesheet version="3.0"
  xmlns:xsl="http://www.w3.org/1999/XSL/Transform"
  xmlns:xs="http://www.w3.org/2001/XMLSchema"
  xmlns:map="http://www.w3.org/2005/xpath-functions/map"
  xmlns:array="http://www.w3.org/2005/xpath-functions/array"
  xmlns:kmd="http://kurento.org/kmd"
  expand-text="yes">

<!-- ============================================================
     Named template: rs-remote-class
     Generates struct + impl block for a remoteClass.
     ============================================================ -->
<xsl:template name="rs-remote-class">
  <xsl:param name="rc" as="map(*)"/>
  <xsl:param name="module_name" as="xs:string"/>
  <xsl:param name="remote_names" as="xs:string*"/>

  <xsl:variable name="doc" select="if (map:contains($rc, 'doc')) then string($rc?doc) else ''"/>
  <xsl:variable name="is_abstract" select="map:contains($rc, 'abstract') and $rc?abstract = true()"/>
  <xsl:variable name="has_extends" select="map:contains($rc, 'extends') and string($rc?extends) != ''"/>
  <xsl:variable name="has_constructor" select="map:contains($rc, 'constructor')"/>
  <xsl:variable name="has_methods" select="map:contains($rc, 'methods') and array:size($rc?methods) &gt; 0"/>
  <xsl:variable name="has_properties" select="map:contains($rc, 'properties') and array:size($rc?properties) &gt; 0"/>
  <xsl:variable name="has_events" select="map:contains($rc, 'events') and array:size($rc?events) &gt; 0"/>

  <xsl:text>###FILE:{kmd:snake(string($rc?name))}.rs###&#xA;</xsl:text>
  <xsl:text>// AUTO-GENERATED from {$module_name}.kmd.json — do not edit manually&#xA;</xsl:text>
  <xsl:text>#[allow(unused_imports)]&#xA;</xsl:text>
  <xsl:text>use serde_json::Value;&#xA;&#xA;</xsl:text>
  <xsl:text>use crate::client::KurentoClient;&#xA;</xsl:text>
  <xsl:text>use crate::error::KurentoResult;&#xA;</xsl:text>
  <xsl:text>#[allow(unused_imports)]&#xA;</xsl:text>
  <xsl:text>use super::*;&#xA;&#xA;</xsl:text>

  <!-- struct definition -->
  <xsl:if test="$doc != ''">
    <xsl:value-of select="kmd:rsdoc($doc, '')"/>
  </xsl:if>
  <xsl:text>pub struct {$rc?name} {{&#xA;</xsl:text>
  <xsl:text>    client: KurentoClient,&#xA;</xsl:text>
  <xsl:text>    object_id: String,&#xA;</xsl:text>
  <xsl:text>}}&#xA;&#xA;</xsl:text>

  <!-- impl block -->
  <xsl:text>impl {$rc?name} {{&#xA;</xsl:text>
  <xsl:text>    /// Creates a new wrapper around an existing server object.&#xA;</xsl:text>
  <xsl:text>    pub fn new(client: KurentoClient, object_id: String) -> Self {{&#xA;</xsl:text>
  <xsl:text>        Self {{ client, object_id }}&#xA;</xsl:text>
  <xsl:text>    }}&#xA;&#xA;</xsl:text>
  <xsl:text>    /// Returns the server-side object ID.&#xA;</xsl:text>
  <xsl:text>    pub fn id(&amp;self) -> &amp;str {{&#xA;</xsl:text>
  <xsl:text>        &amp;self.object_id&#xA;</xsl:text>
  <xsl:text>    }}&#xA;&#xA;</xsl:text>
  <xsl:text>    /// Releases this object on the server.&#xA;</xsl:text>
  <xsl:text>    pub async fn release(&amp;self) -> KurentoResult&lt;()&gt; {{&#xA;</xsl:text>
  <xsl:text>        self.client.release(&amp;self.object_id).await&#xA;</xsl:text>
  <xsl:text>    }}&#xA;</xsl:text>

  <!-- create factory (non-abstract only) -->
  <xsl:if test="$has_constructor and not($is_abstract)">
    <xsl:variable name="ctor" select="$rc?constructor"/>
    <xsl:variable name="ctor_params" select="$ctor?params"/>
    <xsl:variable name="ctor_doc" select="if (map:contains($ctor, 'doc')) then string($ctor?doc) else ''"/>

    <xsl:text>&#xA;</xsl:text>
    <xsl:if test="$ctor_doc != ''">
      <xsl:value-of select="kmd:rsdoc($ctor_doc, '    ')"/>
    </xsl:if>
    <xsl:text>    pub async fn create(&#xA;</xsl:text>
    <xsl:text>        client: &amp;KurentoClient,&#xA;</xsl:text>
    <xsl:for-each select="1 to array:size($ctor_params)">
      <xsl:variable name="p" select="array:get($ctor_params, .)"/>
      <xsl:variable name="is_optional" select="map:contains($p, 'optional') and $p?optional = true()"/>
      <xsl:variable name="raw_type" select="string($p?type)"/>
      <xsl:variable name="base_type" select="if (ends-with($raw_type, '[]')) then substring($raw_type, 1, string-length($raw_type) - 2) else $raw_type"/>
      <xsl:variable name="is_remote" select="$base_type = $remote_names"/>
      <xsl:variable name="ptype" select="kmd:rs_field_type($raw_type, $remote_names, $is_optional)"/>
      <xsl:text>        {kmd:rs_ident(string($p?name))}: </xsl:text>
      <xsl:choose>
        <xsl:when test="$is_remote and not($is_optional)">&amp;str</xsl:when>
        <xsl:when test="$is_remote and $is_optional">Option&lt;&amp;str&gt;</xsl:when>
        <xsl:when test="$ptype = 'String'">&amp;str</xsl:when>
        <xsl:otherwise>{$ptype}</xsl:otherwise>
      </xsl:choose>
      <xsl:text>,&#xA;</xsl:text>
    </xsl:for-each>
    <xsl:text>    ) -> KurentoResult&lt;Self&gt; {{&#xA;</xsl:text>
    <xsl:text>        let mut params = serde_json::Map::new();&#xA;</xsl:text>
    <xsl:for-each select="1 to array:size($ctor_params)">
      <xsl:variable name="p" select="array:get($ctor_params, .)"/>
      <xsl:variable name="is_optional" select="map:contains($p, 'optional') and $p?optional = true()"/>
      <xsl:variable name="sname" select="kmd:rs_ident(string($p?name))"/>
      <xsl:variable name="orig" select="string($p?name)"/>
      <xsl:variable name="raw_type" select="string($p?type)"/>
      <xsl:variable name="base_type" select="if (ends-with($raw_type, '[]')) then substring($raw_type, 1, string-length($raw_type) - 2) else $raw_type"/>
      <xsl:variable name="is_remote" select="$base_type = $remote_names"/>
      <xsl:variable name="is_string" select="$raw_type = 'String'"/>
      <xsl:choose>
        <xsl:when test="$is_optional and ($is_remote or $is_string)">
          <xsl:text>        if let Some(v) = {$sname} {{&#xA;</xsl:text>
          <xsl:text>            params.insert("{$orig}".into(), serde_json::Value::String(v.to_string()));&#xA;</xsl:text>
          <xsl:text>        }}&#xA;</xsl:text>
        </xsl:when>
        <xsl:when test="$is_optional">
          <xsl:text>        if let Some(ref v) = {$sname} {{&#xA;</xsl:text>
          <xsl:text>            params.insert("{$orig}".into(), serde_json::to_value(v).unwrap());&#xA;</xsl:text>
          <xsl:text>        }}&#xA;</xsl:text>
        </xsl:when>
        <xsl:when test="$is_remote or $is_string">
          <xsl:text>        params.insert("{$orig}".into(), serde_json::Value::String({$sname}.to_string()));&#xA;</xsl:text>
        </xsl:when>
        <xsl:otherwise>
          <xsl:text>        params.insert("{$orig}".into(), serde_json::to_value({$sname}).unwrap());&#xA;</xsl:text>
        </xsl:otherwise>
      </xsl:choose>
    </xsl:for-each>
    <xsl:text>        let object_id = client.create("{$rc?name}", params).await?;&#xA;</xsl:text>
    <xsl:text>        Ok(Self::new(client.clone(), object_id))&#xA;</xsl:text>
    <xsl:text>    }}&#xA;</xsl:text>
  </xsl:if>

  <!-- property getters/setters -->
  <xsl:if test="$has_properties">
    <xsl:for-each select="1 to array:size($rc?properties)">
      <xsl:variable name="prop" select="array:get($rc?properties, .)"/>
      <xsl:variable name="pname" select="string($prop?name)"/>
      <xsl:variable name="ptype" select="kmd:rstype(string($prop?type))"/>
      <xsl:variable name="pdoc" select="if (map:contains($prop, 'doc')) then string($prop?doc) else ''"/>
      <xsl:variable name="is_final" select="map:contains($prop, 'final') and $prop?final = true()"/>
      <xsl:variable name="is_readonly" select="map:contains($prop, 'readOnly') and $prop?readOnly = true()"/>
      <xsl:variable name="getter" select="concat('get', upper-case(substring($pname, 1, 1)), substring($pname, 2))"/>
      <xsl:variable name="setter" select="concat('set', upper-case(substring($pname, 1, 1)), substring($pname, 2))"/>

      <xsl:text>&#xA;</xsl:text>
      <xsl:if test="$pdoc != ''">
        <xsl:value-of select="kmd:rsdoc($pdoc, '    ')"/>
      </xsl:if>
      <xsl:text>    pub async fn {kmd:snake($getter)}(&amp;self) -> KurentoResult&lt;Value&gt; {{&#xA;</xsl:text>
      <xsl:text>        self.client.invoke(&amp;self.object_id, "{$getter}", serde_json::Map::new()).await&#xA;</xsl:text>
      <xsl:text>    }}&#xA;</xsl:text>

      <xsl:if test="not($is_final) and not($is_readonly)">
        <xsl:text>&#xA;</xsl:text>
        <xsl:text>    pub async fn {kmd:snake($setter)}(&amp;self, value: Value) -> KurentoResult&lt;()&gt; {{&#xA;</xsl:text>
        <xsl:text>        let mut params = serde_json::Map::new();&#xA;</xsl:text>
        <xsl:text>        params.insert("{$pname}".into(), value);&#xA;</xsl:text>
        <xsl:text>        self.client.invoke(&amp;self.object_id, "{$setter}", params).await?;&#xA;</xsl:text>
        <xsl:text>        Ok(())&#xA;</xsl:text>
        <xsl:text>    }}&#xA;</xsl:text>
      </xsl:if>
    </xsl:for-each>
  </xsl:if>

  <!-- methods -->
  <xsl:if test="$has_methods">
    <xsl:for-each select="1 to array:size($rc?methods)">
      <xsl:variable name="meth" select="array:get($rc?methods, .)"/>
      <xsl:variable name="mname" select="string($meth?name)"/>
      <xsl:variable name="mdoc" select="if (map:contains($meth, 'doc')) then string($meth?doc) else ''"/>
      <xsl:variable name="has_return" select="map:contains($meth, 'return')"/>
      <xsl:variable name="return_type" select="if ($has_return) then string($meth?return?type) else 'void'"/>
      <xsl:variable name="params" select="$meth?params"/>

      <xsl:text>&#xA;</xsl:text>
      <xsl:if test="$mdoc != ''">
        <xsl:value-of select="kmd:rsdoc($mdoc, '    ')"/>
      </xsl:if>
      <xsl:text>    pub async fn {kmd:snake($mname)}(&#xA;</xsl:text>
      <xsl:text>        &amp;self,&#xA;</xsl:text>
      <xsl:for-each select="1 to array:size($params)">
        <xsl:variable name="p" select="array:get($params, .)"/>
        <xsl:variable name="is_optional" select="map:contains($p, 'optional') and $p?optional = true()"/>
        <xsl:variable name="raw_type" select="string($p?type)"/>
        <xsl:variable name="base_type" select="if (ends-with($raw_type, '[]')) then substring($raw_type, 1, string-length($raw_type) - 2) else $raw_type"/>
        <xsl:variable name="is_remote" select="$base_type = $remote_names"/>
        <xsl:variable name="ptype" select="kmd:rs_field_type($raw_type, $remote_names, $is_optional)"/>
        <xsl:text>        {kmd:rs_ident(string($p?name))}: </xsl:text>
        <xsl:choose>
          <xsl:when test="$is_remote and not($is_optional)">&amp;str</xsl:when>
          <xsl:when test="$is_remote and $is_optional">Option&lt;&amp;str&gt;</xsl:when>
          <xsl:when test="$ptype = 'String'">&amp;str</xsl:when>
          <xsl:otherwise>{$ptype}</xsl:otherwise>
        </xsl:choose>
        <xsl:text>,&#xA;</xsl:text>
      </xsl:for-each>
      <xsl:text>    ) -> KurentoResult&lt;Value&gt; {{&#xA;</xsl:text>
      <xsl:choose>
        <xsl:when test="array:size($params) = 0">
          <xsl:text>        self.client.invoke(&amp;self.object_id, "{$mname}", serde_json::Map::new()).await&#xA;</xsl:text>
        </xsl:when>
        <xsl:otherwise>
          <xsl:text>        let mut params = serde_json::Map::new();&#xA;</xsl:text>
          <xsl:for-each select="1 to array:size($params)">
            <xsl:variable name="p" select="array:get($params, .)"/>
            <xsl:variable name="is_optional" select="map:contains($p, 'optional') and $p?optional = true()"/>
            <xsl:variable name="sname" select="kmd:rs_ident(string($p?name))"/>
            <xsl:variable name="orig" select="string($p?name)"/>
            <xsl:variable name="raw_type" select="string($p?type)"/>
            <xsl:variable name="base_type" select="if (ends-with($raw_type, '[]')) then substring($raw_type, 1, string-length($raw_type) - 2) else $raw_type"/>
            <xsl:variable name="is_remote" select="$base_type = $remote_names"/>
            <xsl:variable name="is_string" select="$raw_type = 'String'"/>
            <xsl:choose>
              <xsl:when test="$is_optional and ($is_remote or $is_string)">
                <xsl:text>        if let Some(v) = {$sname} {{&#xA;</xsl:text>
                <xsl:text>            params.insert("{$orig}".into(), serde_json::Value::String(v.to_string()));&#xA;</xsl:text>
                <xsl:text>        }}&#xA;</xsl:text>
              </xsl:when>
              <xsl:when test="$is_optional">
                <xsl:text>        if let Some(ref v) = {$sname} {{&#xA;</xsl:text>
                <xsl:text>            params.insert("{$orig}".into(), serde_json::to_value(v).unwrap());&#xA;</xsl:text>
                <xsl:text>        }}&#xA;</xsl:text>
              </xsl:when>
              <xsl:when test="$is_remote or $is_string">
                <xsl:text>        params.insert("{$orig}".into(), serde_json::Value::String({$sname}.to_string()));&#xA;</xsl:text>
              </xsl:when>
              <xsl:otherwise>
                <xsl:text>        params.insert("{$orig}".into(), serde_json::to_value({$sname}).unwrap());&#xA;</xsl:text>
              </xsl:otherwise>
            </xsl:choose>
          </xsl:for-each>
          <xsl:text>        self.client.invoke(&amp;self.object_id, "{$mname}", params).await&#xA;</xsl:text>
        </xsl:otherwise>
      </xsl:choose>
      <xsl:text>    }}&#xA;</xsl:text>
    </xsl:for-each>
  </xsl:if>

  <!-- event subscribe methods -->
  <xsl:if test="$has_events">
    <xsl:for-each select="1 to array:size($rc?events)">
      <xsl:variable name="evt_name" select="array:get($rc?events, .)"/>
      <xsl:text>&#xA;</xsl:text>
      <xsl:text>    /// Subscribe to [`{$evt_name}`] events.&#xA;</xsl:text>
      <xsl:text>    pub async fn on_{kmd:snake(string($evt_name))}(&#xA;</xsl:text>
      <xsl:text>        &amp;self,&#xA;</xsl:text>
      <xsl:text>        callback: impl Fn(Value) + Send + Sync + 'static,&#xA;</xsl:text>
      <xsl:text>    ) -> KurentoResult&lt;String&gt; {{&#xA;</xsl:text>
      <xsl:text>        self.client.subscribe(&amp;self.object_id, "{$evt_name}", callback).await&#xA;</xsl:text>
      <xsl:text>    }}&#xA;</xsl:text>
    </xsl:for-each>

    <xsl:text>&#xA;</xsl:text>
    <xsl:text>    /// Unsubscribe from a previously subscribed event.&#xA;</xsl:text>
    <xsl:text>    pub async fn unsubscribe(&amp;self, subscription_id: &amp;str) -> KurentoResult&lt;()&gt; {{&#xA;</xsl:text>
    <xsl:text>        self.client.unsubscribe(&amp;self.object_id, subscription_id).await&#xA;</xsl:text>
    <xsl:text>    }}&#xA;</xsl:text>
  </xsl:if>

  <xsl:text>}}&#xA;</xsl:text>
  <xsl:text>&#xA;###FILE_BOUNDARY###&#xA;</xsl:text>
</xsl:template>

</xsl:stylesheet>
